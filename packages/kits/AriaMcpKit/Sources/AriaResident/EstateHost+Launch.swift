// EstateHost+Launch.swift
//
// One function, `EstateHost.launch()`, over the 150-line limit: its body is one
// ordered wiring sequence whose locals (the topology closures, the cycle
// closures, the settings, the registered signal IDs) feed the launches at its
// end, so it stays whole here rather than being cut by a logic edit.

import Foundation
import AriaMCP
import CognitionKit
import FactExtractionKit
import GeniusLocusKit
// Scoped import: NeuronKit also exports a `TournamentReport`; the estate
// tournament returns GeniusLocusKit's.
import struct GeniusLocusKit.TournamentReport
import LatticeLib
import NeuronKit
import ObserverSink
import os
import PersistenceKit
import Synchronization

extension EstateHost {
    func launch() async throws {
        let kit = self.kit
        let handle = self.handle
        let config = self.config
        let stop = self.stopSignal

        if config.ownership == .host, let marker = config.marker {
            do {
                try Data(marker.contents.utf8).write(to: marker.url, options: .atomic)
                wroteMarker = true
            } catch {
                Logging.stderr.log("AriaResident estate host: marker write failed at \(marker.url.path): \(error)")
                throw EstateHostError.markerWriteFailed(path: marker.url.path)
            }
        }

        // Batch limits first: every duty the governor pays reads them.
        await kit.configureDutyLimits(config.dutyLimits, for: handle)

        // The host declares the resident serve transport for a mount. The default
        // estate's transport is declared by the app that opened it.
        if config.ownership == .host {
            await kit.setServeTransport(handle, .resident)
        }

        // Topology snapshot wiring: the governor writes via topologyHandler, which
        // stores under the estate string the governor passes as its 1st argument
        // (this host's governor passes its estate's `uuidString`). Each host builds
        // its OWN closures over the shared store; the two loaders read under
        // `topologySnapshotKey(for:)` of this host's estate UUID, so closures a host
        // built for another estate would read that estate's snapshot. The handler's
        // 4th argument is the stable topology-inputs fingerprint: persisting it lets
        // a restarting governor skip the full drawer/tunnel/fact read when inputs
        // are unchanged.
        let statsStore = config.statsStore
        let topologyHandler: (@Sendable (String, Date, Data, String) async -> Void)? = statsStore.map { store in
            { @Sendable estate, generatedAt, payload, fingerprint in
                do {
                    try await store.writeTopologySnapshot(
                        estate: estate,
                        generatedAt: generatedAt,
                        payload: payload,
                        fingerprint: fingerprint
                    )
                } catch {
                    Logging.stderr.log("AriaResident topology snapshot write failed: \(error)")
                }
            }
        }
        // One-shot fingerprint loader: the governor calls it once on its first
        // topology duty to learn the persisted fingerprint, so it can skip graph
        // projection, encoding, and rewriting when nothing changed. A failed read
        // is logged to stderr and yields nil, so the governor recomputes.
        let topologyFingerprintLoader: (@Sendable () async -> String?)? = statsStore.map { store in
            Self.topologyFingerprintLoader(store: store, estate: handle.estateUUID)
        }
        // A failed snapshot read is logged to stderr and yields nil, as when no
        // snapshot has been written.
        let topologySnapshotLoader: (@Sendable () async -> Data?)? = statsStore.map { store in
            Self.topologySnapshotLoader(store: store, estate: handle.estateUUID)
        }
        // Monitoring gate for the topology duty: read the LIVE store flag at each
        // due cadence, so flipping monitoring off in moot-mgr stops the recompute
        // at the next interval (and back on resumes it) without a restart.
        // A failed read is logged to stderr and fails OPEN (runs the duty): a
        // transient store error must not freeze topology.
        let topologyGate: (@Sendable () async -> Bool)? = statsStore.map { store in
            Self.topologyGate(store: store)
        }

        // Graph-analytics handler: the CognitionKit-based Keystones +
        // ConstellationLens scan, injected into NeuronKit.AutonomicGovernor as a
        // closure. The governor (NeuronKit) cannot import CognitionKit, which
        // depends on NeuronKit; AriaResident may import both, so the closure is
        // the boundary: NeuronKit stores and calls only an opaque typed closure.
        //
        // Per wing: Keystones ranks load-bearing drawers by eigenvalue centrality
        // over the tunnel graph; ConstellationLens recovers emergent communities
        // by Louvain detection. Running both per wing on the governor's cadence
        // keeps structural signals current for the recall matrix without a
        // manual trigger.
        let graphAnalyticsHandler: (@Sendable (GeniusLocusKit, EstateHandle, Date) async throws -> Void)? = { kit, handle, now in
            let drawers = try await kit.allDrawers(in: handle)
            // Resolve parentNodeIds to display names for per-wing iteration.
            // A drawer stores no wing or room; its wing comes from its parent node.
            let activeDrawers = drawers.filter { $0.tombstonedAt == nil }
            let nodeNames = try await kit.resolveNodeNames(
                handle, parentNodeIds: activeDrawers.map(\.parentNodeId))
            let wings = Set(activeDrawers.compactMap { nodeNames[$0.parentNodeId]?.wing }).sorted()
            for wing in wings {
                // Every wing's Keystones and ConstellationLens run receives the
                // governor's tick instant `now`, unchanged, so all of one tick's
                // scans carry one timestamp (NEURONKIT_SPEC graph-analytics duty;
                // ARIA_MCP_SPEC §11.1).
                _ = try await Keystones.run(kit: kit, handle: handle, wing: wing, topK: 100, now: now)
                _ = try await ConstellationLens.run(kit: kit, handle: handle, wing: wing, now: now)
            }
        }

        // The estate's VectorStore is read before the governor is built so the
        // HNSW maintenance seam is wired from the first tick; a two-phase init
        // would leave the governor with nil maintenance on that tick.
        let vectorStore = await kit.registeredVectorStore(for: handle)
        let hnswMaint: (any HNSWGraphMaintenance)? = vectorStore.map {
            EstateHNSWGraphMaintenance(vectorStore: $0)
        }

        let governor = AutonomicGovernor(
            kit: kit,
            handle: handle,
            baseTickMs: config.brainTickMs,
            topologyHandler: topologyHandler,
            topologyFingerprintLoader: topologyFingerprintLoader,
            topologySnapshotLoader: topologySnapshotLoader,
            topologyGate: topologyGate,
            graphAnalyticsHandler: graphAnalyticsHandler,
            hnswMaintenance: hnswMaint,
            // The pool locations come from the config: the production config
            // carries LatticeLib's platform paths, a test carries its own or nil.
            poolDirectory: config.poolDirectory,
            poolTableArtifactURL: config.poolTableArtifactURL,
            // The governor's tick clock: the wall clock in production, a pinned
            // instant in a test.
            clock: config.governorClock
        )

        let factExtractionReport: FactExtractionStartupReport
        do {
            factExtractionReport = FactExtractionStartupReport(
                master: try await kit.provisionedPreference(.factExtraction, for: handle))
        } catch {
            factExtractionReport = FactExtractionStartupReport(
                masterReadFailure: redactPostgresSecrets("\(error)", connectionString: config.connectionSecret))
        }
        if let line = factExtractionReport.line { Logging.stderr.log(line) }
        let factExtractionSetting = factExtractionReport.setting
        let factExtractor = await config.factExtractorFactory?()
        let factExtractionCycleClosure = await AriaResident.resolveFactExtractionCycle(
            setting: factExtractionSetting,
            extractor: factExtractor,
            qualification: await config.factQualifierFactory?(),
            kit: kit,
            handle: handle,
            secret: config.connectionSecret)

        let consolidationSetting = await Self.preferenceDefaultingOn(
            .consolidation, label: ".consolidation", kit: kit, handle: handle, secret: config.connectionSecret)
        let contradictionSweepSetting = await Self.preferenceDefaultingOn(
            .contradictionSweep, label: ".contradictionSweep", kit: kit, handle: handle,
            secret: config.connectionSecret)
        // Live consolidation cycle: one bounded sweep per daily fire under the
        // production distill function. Registration follows the live switch.
        let consolidationCycleClosure: @Sendable (Date) async throws -> ConsolidationSweepReport =
            { @Sendable now in
                try await kit.consolidationSweepReport(
                    handle: handle,
                    distillFn: GeniusLocusKit.consolidationDistillFn,
                    now: now)
            }
        // Live contradiction sweep: the typed rule sweep plus the lexical pass at
        // their default registry/model/probe/top-K parameters.
        let contradictionSweepCycleClosure: @Sendable (Date) async throws -> ConflictTunnelProposalReport =
            { @Sendable now in
                try await kit.proposeConflictTunnels(in: handle, now: now)
            }
        let maintenanceSetting = await Self.preferenceDefaultingOn(
            .maintenance, label: ".maintenance", kit: kit, handle: handle, secret: config.connectionSecret)
        let maintenanceDaemon = await governor.maintenance
        let maintenanceCycleClosure: @Sendable (Date) async throws -> Int =
            { @Sendable now in
                try await maintenanceDaemon.triggerMaintenanceCycle(
                    now: now, categories: [.tombstone]).tombstoneCandidates
            }
        let decayCycleClosure: @Sendable (Date) async throws -> Int =
            { @Sendable now in
                try await maintenanceDaemon.triggerMaintenanceCycle(
                    now: now, categories: [.decay]).decayCandidates
            }
        let byReferenceCycleClosure: @Sendable (Date) async throws -> Int =
            { @Sendable now in
                try await maintenanceDaemon.triggerMaintenanceCycle(
                    now: now, categories: [.byReference]).byReferenceDrifts
            }

        let adaptiveRecallSetting = await Self.preferenceDefaultingOn(
            .adaptiveRecall, label: ".adaptiveRecall", kit: kit, handle: handle, secret: config.connectionSecret)
        let foldCycleClosure: @Sendable (Date) async throws -> Void =
            { @Sendable now in
                try await kit.runTemporalCausalityFold(handle, now: now)
            }
        let trainingCycleClosure: @Sendable (Date) async throws -> String =
            { @Sendable now in
                try await kit.runTrainingTick(handle, now: now)
            }
        let tournamentCycleClosure: @Sendable (Date) async throws -> TournamentReport =
            { @Sendable now in
                try await kit.endOfDayTournament(handle, now: now)
            }

        // Standing-signal bootstrap. The governor calls `kit.signalTick` every
        // tick, but until a scheduler is registered for the estate `signalTick`
        // throws `schedulerNotStarted` and benign-skips, so the propose/associate
        // emission loop never runs. The architecture-spec default standing
        // signals are registered here, ONCE, before the governor loop starts.
        //
        // dreamingCycle is left as the DEFAULT no-op: the heavy dreaming cycle is
        // driven by the governor's own `dreaming.pump`, and the scheduler's
        // weekly `DreamingSignal` must not double-drive it.
        //
        // Best-effort: a registration failure logs and the governor still runs
        // (signalTick keeps benign-skipping). With no registered VectorStore no
        // registration is attempted: a fallback store would register a vector
        // signal that scans an empty throwaway estate.
        var registeredSignalIDs: [String: SignalID] = [:]
        let scoutPreviousFire = OSAllocatedUnfairLock<Date?>(initialState: nil)
        if let vectorStore = vectorStore {
            do {
                registeredSignalIDs = try await kit.registerDefaultStandingSignals(
                    in: handle,
                    vectorStore: vectorStore,
                    huntCycle: { now in
                        let previous = scoutPreviousFire.withLock { previous in
                            defer { previous = now }
                            return previous
                        }
                        let report = try await kit.huntContradictions(
                            in: handle,
                            filedAfter: scoutFiledAfter(
                                now: now,
                                previousFire: previous,
                                lookback: ContradictionScoutSignal.huntLookbackSeconds),
                            now: now)
                        return (report.proposed.count, report.borderline.count)
                    },
                    // Without this closure the anomaly signal registers its no-op
                    // default and drawer bit 26 is never set in a resident estate.
                    // Enqueue only: the anomaly duty worker scores owed
                    // containers off the tick, and only the containers touched
                    // since their last scoring.
                    anomalyCycle: { now in
                        try await AriaResident.enqueueSignalDuty(.anomalySweep, kit: kit, handle: handle, now: now)
                    },
                    // Enqueue only: the span-encode duty worker encodes drawers
                    // whose bit 27 is clear under the registered encoder and
                    // writes their int8 span rows, off the tick.
                    spanEncodeCycle: { now in
                        try await AriaResident.enqueueSignalDuty(.spanEncode, kit: kit, handle: handle, now: now)
                    },
                    factExtractionCycle: factExtractionCycleClosure ?? { _ in 0 },
                    consolidationCycle: consolidationSetting == .off ? nil : consolidationCycleClosure,
                    contradictionSweepCycle: contradictionSweepSetting == .off ? nil : contradictionSweepCycleClosure,
                    maintenanceCycle: maintenanceSetting == .off ? nil : maintenanceCycleClosure,
                    decayCycle: maintenanceSetting == .off ? nil : decayCycleClosure,
                    byReferenceCycle: maintenanceSetting == .off ? nil : byReferenceCycleClosure,
                    foldCycle: adaptiveRecallSetting == .off ? nil : foldCycleClosure,
                    trainingCycle: adaptiveRecallSetting == .off ? nil : trainingCycleClosure,
                    tournamentCycle: adaptiveRecallSetting == .off ? nil : tournamentCycleClosure,
                    // Date() is permitted here: the host is the boundary.
                    now: Date()
                )
                if let spec = AriaResident.startupFactExtractionSpec(
                    cycle: factExtractionCycleClosure, cadenceSeconds: config.factExtractionCadenceSeconds) {
                    if let defaultID = registeredSignalIDs[FactExtractionSignal.signalName] {
                        _ = try await kit.signalUnregister(defaultID, in: handle)
                    }
                    registeredSignalIDs[FactExtractionSignal.signalName] = try await kit.registerStandingSignal(
                        spec, in: handle, now: Date())
                }
                Logging.stderr.log("AriaResident standing signals registered (\(GeniusLocusKit.defaultStandingSignalNames.count) defaults; consolidation=\(consolidationSetting.rawValue) contradictionSweep=\(contradictionSweepSetting.rawValue) maintenance=\(maintenanceSetting.rawValue) \(factExtractionReport.standingField(extractorBuilt: factExtractor != nil)))")
            } catch {
                Logging.stderr.log("AriaResident standing-signal registration failed (governor will benign-skip signalTick): \(redactPostgresSecrets("\(error)", connectionString: config.connectionSecret))")
            }
        } else {
            Logging.stderr.log("AriaResident standing signals NOT registered (no VectorStore for estate; governor signalTick will benign-skip)")
        }

        // The basis retrain's heartbeat: one stderr line per report, so a retrain
        // that runs for hours is never silent. The kit records the report for
        // moot_rebuild_status; the host prints it.
        await kit.setRebuildProgressObserver(handle) { progress in
            Logging.stderr.log(
                "AriaResident reindex: \(progress.phase.rawValue) \(progress.modelID) — \(progress.done)/\(progress.total)")
        }
        // A full container-centroid rebuild runs for minutes inside one span
        // batch: one line per 10,000 sources folded.
        await kit.setCentroidRebuildProgressObserver(handle) { progress in
            Logging.stderr.log("AriaResident container centroids — \(progress.done)/\(progress.total) sources")
        }

        // ---- Launches. Nothing below awaits before it records what it started.

        self.governor = governor
        self.governorRunTask = Task { await governor.run() }

        let initialSignalIDs = registeredSignalIDs
        let factResolveLatch = FactExtractionResolveLatch(
            startSetting: factExtractionSetting,
            startCycleResolved: factExtractionCycleClosure != nil,
            startSignalRegistered: initialSignalIDs[FactExtractionSignal.signalName] != nil)
        launchWorker { stop in
            await Self.runPreferenceReconciliation(
                stop: stop, initialIDs: initialSignalIDs, factResolveLatch: factResolveLatch,
                kit: kit, handle: handle, config: config,
                consolidationCycleClosure: consolidationCycleClosure,
                contradictionSweepCycleClosure: contradictionSweepCycleClosure,
                maintenanceCycleClosure: maintenanceCycleClosure,
                decayCycleClosure: decayCycleClosure,
                byReferenceCycleClosure: byReferenceCycleClosure,
                foldCycleClosure: foldCycleClosure,
                trainingCycleClosure: trainingCycleClosure,
                tournamentCycleClosure: tournamentCycleClosure)
        }

        let schedule = DutySchedule(
            factCadenceSeconds: config.dutyCadenceSeconds, fastCadenceSeconds: config.fastCadenceSeconds,
            slowDutySeconds: config.slowDutySeconds, anomalySweepSeconds: config.anomalySweepSeconds)
        let duties: [(kind: DutyKind, enqueues: Bool)] = [
            (.spanEncode, true),
            (.subjectBackfill, true),
            (.factExtraction, true),
            (.latticeScore, true),
            (.wingLexicon, true),
            (.roomTopics, true),
            (.chestRebin, true),
            (.anomalySweep, true),
            (.factsBackfill, false),
            (.retrainBasis, false),
            (.rootRebuild, true),
        ]
        for duty in duties {
            launchWorker { stop in
                await Self.runDutyWorker(
                    stop: stop, kind: duty.kind, period: schedule.period(for: duty.kind),
                    enqueues: duty.enqueues, kit: kit, handle: handle, secret: config.connectionSecret)
            }
        }
        for body in testWorkerBodies {
            launchWorker { stop in
                // A test body is one claim. A short pause between claims keeps a
                // body that returns at once from spinning.
                while !Task.isCancelled && !stop.isStopped {
                    await body()
                    await stop.sleep(for: .milliseconds(10))
                }
            }
        }

        if config.launchesDerivedAccelerators && !config.frozen {
            self.acceleratorTask = Task {
                do {
                    try await kit.rebuildDerivedAccelerators(for: handle, now: config.launchNow, frozen: false)
                    Logging.stderr.log("derived accelerators rebuilt (background)")
                } catch {
                    if !stop.isStopped {
                        Logging.stderr.log("warning: matrix refresh failed: \(redactPostgresSecrets(String(describing: error), connectionString: config.connectionSecret))")
                    }
                }
            }
        }
    }
}
