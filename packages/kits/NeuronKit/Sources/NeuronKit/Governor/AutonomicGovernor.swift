// Over 150 lines: the actor's methods read and write its private stored state, and the graph-centrality duty logs through the file-private `logger`, so they stay here (S-551 item 4).

import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import OSLog
import SubstrateTypes

/// Fleet-standard OSLog channel for the AutonomicGovernor.
///
/// Binds `NeuronKitLogging.subsystem` (default "com.mootx01.kit") with
/// category "NeuronKit" (the module name).
/// Private to this file — callers use the module-level `logger` symbol defined here.
private let logger = Logger(subsystem: NeuronKitLogging.subsystem, category: "NeuronKit")

func governorError(_ message: String) {
    logger.error("\(message, privacy: .public)")
    FileHandle.standardError.write(Data((message + "\n").utf8))
}

/// The resident Autonomic Governor.
///
/// mootx01 is the headless resident server that owns the whole vertical, so it
/// is what triggers the Brain. This loop drives the Brain's cadence work on each
/// daemon's own interval: dreaming (NeuronKit), maintenance (NeuronKit), and the
/// standing-signal scheduler (GeniusLocusKit). It runs alongside the HTTP
/// transport for the lifetime of the resident process.
///
/// LAYERING: The AutonomicGovernor lives in NeuronKit because it coordinates
/// NeuronKit's own daemons (DreamingDaemon, MaintenanceDaemon) and presses
/// GeniusLocusKit buttons (signalTick, registerGraphCache, registerPreferenceStore).
/// The MCP / AriaMcpKit host starts the governor and injects host-coupled
/// concerns (topology snapshot handler, topology monitoring gate, graph-analytics
/// handler) as closures so NeuronKit never imports AriaMcpKit or CognitionKit.
/// The injection seam is the same pattern as the existing `topologyHandler`.
///
/// DETERMINISM (ARIA_MCP_SPEC §9/§17): the loop is the ONLY scheduler. It reads
/// the clock once per tick and injects that `now` into every daemon; the daemons
/// never read `Date()` themselves (the conformance contract). Each daemon
/// self-gates on its own interval — `pump(now:)` returns `nil` until its interval
/// has elapsed — so the loop can tick at a coarse base granularity and let each
/// daemon decide whether to fire.
///
/// RESILIENCE: a pump failure logs to stderr and the loop continues — the
/// governor must never crash the daemon. `requestStop()` and task cancellation
/// (process shutdown) both end the loop cleanly; neither is treated as a pump
/// error (which would busy-spin). `stop()` then waits for the in-flight duties.
///
/// POLICY: cadence policy is loaded from the estate manifest on start; spec
/// defaults (dreaming 300 s, maintenance 5 min) apply when nothing is stored.
///
/// AUTO-REINDEX: the public init constructs the DreamingDaemon with an
/// `EstateCorpusGrowthProbe`, so distributional embedding bases are retrained
/// automatically when corpus growth crosses the threshold. The governor logs
/// "auto-reindex: on" at startup. The public init always passes the probe, so
/// that line is accurate for every governor a host starts.
public actor AutonomicGovernor {

    /// The estate reads and duties the tick drives, bound to one estate.
    private let substrate: GovernorSubstrate
    private let dreaming: DreamingDaemon
    /// Whether an HNSW maintenance handle was provided at construction.
    private let hnswMaintenanceInstalled: Bool
    /// The estate's maintenance daemon. The governor tick does not pump it:
    /// the resident wires the three maintenance-family standing signals
    /// (`maintenance-daemon`, `decay-sweep`, `by-reference-validity`) to
    /// `triggerMaintenanceCycle(now:categories:)` on this actor, so each scan
    /// category runs on its own signal cadence through `signalTick`.
    public let maintenance: MaintenanceDaemon
    /// Base loop granularity in milliseconds — the sampling resolution for the
    /// daemons' own (longer) cadences, not a cadence itself.
    private let baseTickMs: Int
    private let graphAnalyticsIntervalMs: Int
    private let graphAnalyticsGate = GraphAnalyticsChangeGate()
    private var lastGraphAnalyticsFired: Date? = nil
    private let graphCentralityIntervalMs: Int
    private var lastGraphCentralityFired: Date? = nil
    /// How often the preference producer (preferenceScan) fires — fits per-drawer
    /// Bradley-Terry preference strengths from the recall-trace reward history and
    /// registers the PreferenceStore the recall `preference` column reads. Default
    /// 10 minutes; pass 0 in tests to fire on every tick.
    private let preferenceIntervalMs: Int
    /// Wall-clock instant of the most recent preferenceScan dispatch. Nil on first
    /// tick so the producer fires immediately at startup (the `preference` column
    /// is live from the first cadence, not after a delay).
    private var lastPreferenceFired: Date? = nil
    /// Cadence for the topology snapshot duty in milliseconds.
    /// Configurable via MOOTX01_TOPOLOGY_CADENCE_SECONDS (default 300 s).
    /// Pass 0 in tests to fire on every tick.
    private let topologyCadenceMs: Int
    /// Wall-clock instant of the most recent topologySnapshotDuty dispatch.
    /// Nil on first tick so the duty fires immediately at startup.
    private var lastTopologySnapshotFired: Date? = nil
    /// Loads the persisted topology fingerprint for this estate on start, so the
    /// first post-restart duty can compare against it and skip the `graphTopology`
    /// recompute when nothing changed. Injected by the host (reads ObserverSink);
    /// nil = no persistence (the first duty always recomputes). Symmetric to
    /// `topologyHandler`.
    private let topologyFingerprintLoader: (@Sendable () async -> String?)?
    /// Whether the persisted fingerprint has been loaded into
    /// `lastTopologyFingerprint` yet (one-shot, on the first topology duty).
    private var topologyFingerprintLoaded = false
    /// Monitoring gate for the topology duty. Checked at each due cadence
    /// BEFORE any estate read or compute: false skips the entire duty for
    /// that interval ("off is free"). Nil = always run. Injected by the host
    /// from the stats store's live monitoring flag, so a moot-mgr on/off flip
    /// takes effect at the next cadence without restart.
    private let topologyGate: (@Sendable () async -> Bool)?
    private var lastTopologyFingerprint: String? = nil
    private var lastTopologyInputsReadAt: Date? = nil
    /// Minimum spacing between PoolReducer (novel-token merge-back) passes, in
    /// milliseconds. Default 0 — NEAR-REALTIME: considered every tick. The reducer
    /// seeds, reconciles and loads the artifact before scanning; the governor
    /// swaps only when !isNoop. A positive MOOTX01_POOL_REDUCE_CADENCE_SECONDS
    /// sets a minimum spacing (test determinism / load throttling).
    private let poolReduceCadenceMs: Int
    /// Wall-clock instant of the most recent PoolReducer run. Nil on first tick
    /// so the reduce fires immediately at startup (folding any pool accumulated
    /// while the daemon was down).
    private var lastPoolReduceFired: Date? = nil
    /// Pool directory the reducer scans, resolved once at construction from the
    /// LatticeLib convention (LATTICE_POOL_DIR or the platform default). Nil only
    /// in tests that opt out of the reduce path.
    private let poolDirectory: URL?
    /// Writable WordClassTable artifact the reducer merges into (sibling of the
    /// pool directory). Resolved once at construction. Nil only in tests.
    private let poolTableArtifactURL: URL?
    /// Injected for deterministic tests; production reads the wall clock.
    private let clock: @Sendable () -> Date
    /// Identity source called once for each dreaming entry-point invocation.
    private let sessionIDSource: @Sendable () -> String
    /// Minimum spacing between GC sweep passes, in milliseconds.
    /// Default 30 000 (30 s = 2× the DrainLease TTL of 15 s). The sweep is a
    /// cheap probe-only read; 30 s gives enough margin that a stale lease
    /// (TTL-expired after 15 s without heartbeat) is detected in at most one
    /// TTL interval after the drainer dies. Pass 0 in tests to fire every tick.
    private let gcSweepIntervalMs: Int
    /// Wall-clock instant of the most recent GC sweep. Nil on first tick so the
    /// sweep fires immediately at startup (catches any orphaned cur rows from a
    /// previous crashed session before the first drain fires).
    private var lastGCSweepFired: Date? = nil
    /// Stop flag, duty Task registry, and inter-tick sleeper. Lock-protected, so
    /// `requestStop()` can run from any thread without awaiting the actor.
    /// See `GovernorStopRegistry` for the spawn/stop interleaving rules.
    private nonisolated let stopRegistry = GovernorStopRegistry()
    /// True while `run()` is executing. `stop()` waits for `run()` to return only
    /// when this is set; with no run in progress there is nothing to wait for.
    private var runActive = false
    /// Continuations held by `stop()` callers until `run()` returns.
    private var runWaiters: [CheckedContinuation<Void, Never>] = []

    public init(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        baseTickMs: Int = 5000,
        graphAnalyticsIntervalMs: Int = autonomicGovernorGraphWindowMs,
        graphCentralityIntervalMs: Int = autonomicGovernorGraphWindowMs,
        preferenceIntervalMs: Int = 600_000,
        topologyCadenceMs: Int = autonomicGovernorDefaultTopologyCadenceMs(),
        poolReduceCadenceMs: Int = autonomicGovernorDefaultPoolReduceCadenceMs(),
        // Topology snapshot handler: called by topologySnapshotDuty when a
        // snapshot is ready, with (estateID, generatedAt, jsonBytes, fingerprint).
        // Nil when no stats store is configured (no consumer to write to). The
        // host (AriaResident) injects it so NeuronKit never imports ObserverSink.
        // The fingerprint is persisted beside the snapshot so the next process
        // start can skip the recompute when the estate is unchanged.
        topologyHandler: (@Sendable (String, Date, Data, String) async -> Void)? = nil,
        topologyFingerprintLoader: (@Sendable () async -> String?)? = nil,
        // Loads the previous persisted snapshot when an estate must be
        // reprojected, to preserve stable aggregate identities and coordinates
        // across growth, splits, and merges. The versioned fingerprint can also
        // force this path for a coordinate-frame upgrade with unchanged inputs.
        topologySnapshotLoader: (@Sendable () async -> Data?)? = nil,
        topologyGate: (@Sendable () async -> Bool)? = nil,
        // Graph analytics handler: the host (AriaMcpKit) injects the
        // CognitionKit-based Keystones + Constellation scan, called on its
        // cadence with the live kit, handle, and the tick's `now`. Nil = no graph
        // analytics duty. This injection seam keeps NeuronKit free of CognitionKit
        // (CognitionKit depends on NeuronKit, so importing it here would invert
        // the layer stack).
        graphAnalyticsHandler: (@Sendable (GeniusLocusKit, EstateHandle, Date) async throws -> Void)? = nil,
        // HNSW maintenance seam: the host (AriaMcpKit) injects an
        // EstateHNSWGraphMaintenance wrapping the estate's VectorStore. Nil = no
        // HNSW graph maintenance (BETA's tombstone compaction and generation
        // reclaim are silently skipped). Production governor always passes a
        // live instance.
        hnswMaintenance: (any HNSWGraphMaintenance)? = nil,
        // Pool paths default to the LatticeLib-resolved convention. Tests pass
        // explicit temp paths (or nil to skip the reduce path entirely).
        poolDirectory: URL? = NovelPoolSubmitter.poolDirectory(),
        poolTableArtifactURL: URL? = NovelPoolSubmitter.tableArtifactURL(),
        // Pass 0 in tests to fire every tick.
        gcSweepIntervalMs: Int = 30_000,
        // Sanctioned outermost real-clock default; daemon timestamps use this injected seam.
        clock: @escaping @Sendable () -> Date = { Date() },
        // Sanctioned outermost real-identity default; cycles use this injected seam.
        sessionIDSource: @escaping @Sendable () -> String = { UUID().uuidString.lowercased() }
    ) {
        // Bind the tick's reads and duties, and the daemons' production
        // adapters, to the live estate (see `GovernorSubstrate.estate` and
        // `GovernorDaemonSeams.estate`).
        self.init(
            substrate: .estate(
                kit: kit,
                handle: handle,
                graphAnalyticsHandler: graphAnalyticsHandler,
                topologyHandler: topologyHandler,
                topologySnapshotLoader: topologySnapshotLoader),
            daemonSeams: .estate(kit: kit, handle: handle),
            hnswMaintenance: hnswMaintenance,
            baseTickMs: baseTickMs,
            graphAnalyticsIntervalMs: graphAnalyticsIntervalMs,
            graphCentralityIntervalMs: graphCentralityIntervalMs,
            preferenceIntervalMs: preferenceIntervalMs,
            topologyCadenceMs: topologyCadenceMs,
            poolReduceCadenceMs: poolReduceCadenceMs,
            topologyFingerprintLoader: topologyFingerprintLoader,
            topologyGate: topologyGate,
            poolDirectory: poolDirectory,
            poolTableArtifactURL: poolTableArtifactURL,
            gcSweepIntervalMs: gcSweepIntervalMs,
            clock: clock,
            sessionIDSource: sessionIDSource)
    }

    /// Builds a governor over an already-bound substrate and daemon seams.
    ///
    /// The public init binds both to a live estate and delegates here. Tests
    /// pass fakes to drive tick, run and stop with no estate. Every parameter
    /// is explicit, with no defaults: the public init's defaults are the only
    /// ones, so a test that relies on a default goes through the public init.
    ///
    /// The dreaming daemon is built here with `hnswMaintenance`, the same value
    /// the tick reports `hnswReclaimFired` against.
    init(
        substrate: GovernorSubstrate,
        daemonSeams: GovernorDaemonSeams,
        hnswMaintenance: (any HNSWGraphMaintenance)?,
        baseTickMs: Int,
        graphAnalyticsIntervalMs: Int,
        graphCentralityIntervalMs: Int,
        preferenceIntervalMs: Int,
        topologyCadenceMs: Int,
        poolReduceCadenceMs: Int,
        topologyFingerprintLoader: (@Sendable () async -> String?)?,
        topologyGate: (@Sendable () async -> Bool)?,
        poolDirectory: URL?,
        poolTableArtifactURL: URL?,
        gcSweepIntervalMs: Int,
        clock: @escaping @Sendable () -> Date,
        sessionIDSource: @escaping @Sendable () -> String
    ) {
        self.substrate = substrate
        self.hnswMaintenanceInstalled = hnswMaintenance != nil
        self.baseTickMs = baseTickMs
        self.graphAnalyticsIntervalMs = graphAnalyticsIntervalMs
        self.graphCentralityIntervalMs = graphCentralityIntervalMs
        self.preferenceIntervalMs = preferenceIntervalMs
        self.topologyCadenceMs = topologyCadenceMs
        self.poolReduceCadenceMs = poolReduceCadenceMs
        self.poolDirectory = poolDirectory
        self.poolTableArtifactURL = poolTableArtifactURL
        self.topologyFingerprintLoader = topologyFingerprintLoader
        self.topologyGate = topologyGate
        self.gcSweepIntervalMs = gcSweepIntervalMs
        self.clock = clock
        self.sessionIDSource = sessionIDSource
        self.dreaming = DreamingDaemon(
            reader: daemonSeams.dreamingReader,
            sink: daemonSeams.dreamingSink,
            rewardSource: daemonSeams.rewardSource,
            policyStore: daemonSeams.dreamingPolicyStore,
            growthProbe: daemonSeams.growthProbe,
            thetaRetrainHook: daemonSeams.thetaRetrainHook,
            hnswMaintenance: hnswMaintenance
        )
        self.maintenance = MaintenanceDaemon(
            reader: daemonSeams.maintenanceReader,
            sink: daemonSeams.maintenanceSink,
            policyStore: daemonSeams.maintenancePolicyStore,
            performanceHealthDuty: daemonSeams.performanceHealthDuty
        )
    }


    /// Whether `requestStop()` has been called. One-way: it never returns to
    /// `false`, and a governor that has been stopped never starts a new loop.
    public nonisolated var isStopRequested: Bool {
        stopRegistry.isStopRequested
    }

    /// Number of duty Tasks this governor has spawned that have not yet finished.
    /// Reads zero once `stop()` has returned.
    public var inFlightDutyCount: Int {
        stopRegistry.inFlightCount
    }

    /// Asks the run loop to stop. One-way, idempotent, and non-blocking: it sets
    /// the stop flag and wakes the inter-tick sleep, then returns without waiting.
    /// No duty Task starts after this call. Use `stop()` to also wait for the
    /// loop and the in-flight duties to finish.
    public nonisolated func requestStop() {
        stopRegistry.requestStop()
    }

    /// Stops the governor and waits until it is quiet.
    ///
    /// Calls `requestStop()`, then waits for a running `run()` to return (it
    /// finishes the tick in progress, never interrupts one), then waits for every
    /// duty Task that was in flight. When no `run()` is active, it returns after
    /// joining whatever duties remain. A second call finds nothing to wait for and
    /// returns at once.
    public func stop() async {
        requestStop()
        if runActive {
            await withCheckedContinuation { (continuation: CheckedContinuation<Void, Never>) in
                runWaiters.append(continuation)
            }
        }
        await stopRegistry.joinDuties()
    }

    /// Run the governor loop until `requestStop()` is called or the task is
    /// cancelled (process shutdown). Returns only after every in-flight duty Task
    /// has finished. Returns at once when the governor was already stopped.
    public func run() async {
        guard !stopRegistry.isStopRequested else { return }
        runActive = true
        await runLoop()
        // Duties spawned before the stop flag was set still run to completion.
        // Joining them here means run() returning implies no duty is still running.
        await stopRegistry.joinDuties()
        runActive = false
        let waiters = runWaiters
        runWaiters.removeAll()
        for waiter in waiters {
            waiter.resume()
        }
    }

    /// The tick loop behind `run()`. Checks the stop flag and the task
    /// cancellation between ticks only, so a tick in progress always completes.
    private func runLoop() async {
        do { try await dreaming.loadPersistedPolicy() }
        catch { governorError("AutonomicGovernor: dreaming policy load failed: \(error)") }
        do { try await maintenance.loadPersistedPolicy() }
        catch { governorError("AutonomicGovernor: maintenance policy load failed: \(error)") }

        // The public init always passes the EstateCorpusGrowthProbe, so auto-reindex
        // is on for every host-started governor; the startup line below states it.
        let tickMs = baseTickMs
        logger.info("AutonomicGovernor started (base tick \(tickMs)ms, auto-reindex: on)")
        while !Task.isCancelled && !stopRegistry.isStopRequested {
            _ = await tick(now: clock())
            // The sleep ends early on stop or cancellation. The loop condition then
            // exits the loop, so nothing here logs-and-continues (that would spin).
            await stopRegistry.sleepBetweenTicks(nanoseconds: UInt64(baseTickMs) * 1_000_000)
        }
        logger.info("AutonomicGovernor stopped")
    }

    /// One governor iteration with an injected `now`. Each daemon self-gates; each
    /// call is isolated so one daemon's failure cannot stop the others or the
    /// loop. Exposed for deterministic tests.
    @discardableResult
    public func tick(now: Date) async -> GovernorReport {
        var dreamingFired = false
        var signalsTicked = false
        var hnswReclaimFired = false

        // REM dispatch table: iterate the shared table so
        // all four cadences are driven uniformly by the governor. The table is
        // defined in RemCycleTable.swift and consumed identically by the
        // dream_runner, so the cycle roster is declared exactly once.
        //
        // ALPHA gate: the timer is due and the dreaming queue is non-empty.
        //   nil  = queue not yet mounted — skip (safe direction).
        //   0    = queue mounted but empty — skip (idle ticks cost nothing).
        //   n>0  = items waiting; proceed to pump + drain.
        // THETA/BETA/OMEGA: purely cadence-gated (each carries its own last-run
        //   timestamp in DreamingDaemonState, persisted via /manifest-backed daemon state).
        // Reader seams are lazy (reads happen inside runCycle), so a tick whose
        // timer is not yet due reads nothing from the estate.
        for entry in remCycleTable {
            switch entry.kind {
            case .alpha:
                // Read pending count once; it drives both the timer path and the event path.
                // nil = queue not yet mounted (skip); 0 = empty (skip); n>0 = proceed.
                let pending = await substrate.dreamingQueuePendingCount()
                // Timer gate: drives the standard ALPHA cycle for .timer and .hybrid modes.
                if await dreaming.timerDue(now: now) {
                    if let count = pending, count > 0 {
                        do { dreamingFired = try await dreaming.pump(now: now, sessionID: sessionIDSource()) != nil }
                        catch { governorError("AutonomicGovernor: \(entry.name) pump error: \(error)") }
                    }
                    // else: nil (not mounted) or 0 (empty) — no-op this tick.
                }
                // Event gate: drives pumpOnEvent for .event and .hybrid trigger modes on
                // every tick, independent of the timer cadence. pumpOnEvent is self-gating —
                // it is a no-op when the daemon's trigger mode is .timer, so timer-only
                // estates pay nothing beyond the nil-check here. This wires near-realtime
                // dreaming for event-driven estates so cycles fire as observations arrive
                // rather than waiting for the next cadence tick.
                if let count = pending, count > 0 {
                    do {
                        if try await dreaming.pumpOnEvent(observationCount: count, now: now, sessionID: sessionIDSource()) != nil {
                            dreamingFired = true
                        }
                    }
                    catch { governorError("AutonomicGovernor: \(entry.name) pumpOnEvent error: \(error)") }
                }
            case .theta:
                if await dreaming.thetaDue(now: now) {
                    do { _ = try await dreaming.runThetaCycle(now: now) }
                    catch { governorError("AutonomicGovernor: \(entry.name) cycle error: \(error)") }
                }
            case .beta:
                if await dreaming.betaDue(now: now) {
                    hnswReclaimFired = hnswMaintenanceInstalled
                    do { _ = try await dreaming.runBetaCycle(now: now) }
                    catch { governorError("AutonomicGovernor: \(entry.name) cycle error: \(error)") }
                }
            case .omega:
                if await dreaming.omegaDue(now: now) {
                    do { _ = try await dreaming.runOmegaCycle(now: now) }
                    catch { governorError("AutonomicGovernor: \(entry.name) cycle error: \(error)") }
                }
            }
        }

        // Standing signals: the resident daemon registers the default standing
        // signals once at bootstrap (AriaResident.runResidentDaemon, before this
        // loop starts), so on the live path signalTick finds a registered
        // scheduler and drives real propose/associate emissions. The
        // schedulerNotStarted branch below remains the safety net: a test
        // governor with no registration, or a defensive path where no VectorStore
        // was available to register against, benign-skips rather than erroring —
        // treating it as an error would spam stderr every tick AND mask real
        // failures. Other (non-schedulerNotStarted) errors are still logged.
        do {
            try await substrate.signalTick(now)
            signalsTicked = true
        } catch let error as GeniusLocusKitError {
            if case .schedulerNotStarted = error {
                // benign — no standing signals registered yet, nothing to tick.
            } else {
                governorError("AutonomicGovernor: signalTick error: \(error)")
            }
        } catch {
            governorError("AutonomicGovernor: signalTick error: \(error)")
        }

        let graphAnalyticsFired = await graphAnalyticsTick(now: now)
        let graphCentralityFired = await graphCentralityTick(now: now)

        // Preference producer: fit per-drawer Bradley-Terry preference strengths
        // from the recall-trace reward history and register the PreferenceStore
        // the recall `preference` column reads. Same cadence shape as the
        // graph-centrality producer (default 10 min, 0 = every tick). First tick
        // fires immediately (lastPreferenceFired is nil) so the `preference`
        // column is live from startup rather than dark for one cadence. The scan
        // runs as a tracked duty Task (preferenceScan is a nonisolated static
        // func — the actor executor is released at its first await, so tick()
        // returns without stalling). Errors are logged and never propagated to
        // tick().
        let preferenceElapsed = lastPreferenceFired.map {
            now.timeIntervalSince($0) * 1000 >= Double(preferenceIntervalMs)
        } ?? true

        if preferenceElapsed {
            lastPreferenceFired = now
            stopRegistry.spawnDuty { [now, scan = substrate.preferenceScan] in
                do { try await scan(now) }
                catch { governorError("AutonomicGovernor: preferenceScan error: \(error)") }
            }
        }

        let topologyFired = await topologySnapshotTick(now: now)

        // GC sweep: reclaim orphaned in-flight (cur) queue rows for streams
        // whose drainer has died without the daemon restarting (mid-run worker
        // death case). Fires at a 30 s cadence (2× DrainLease TTL);
        // first tick fires immediately (lastGCSweepFired nil) to catch jobs left
        // by a previous crashed session before the first drain attempts them.
        // Runs as a tracked duty Task so tick() returns without stalling.
        let gcSweepElapsed = lastGCSweepFired.map {
            now.timeIntervalSince($0) * 1000 >= Double(gcSweepIntervalMs)
        } ?? true
        if gcSweepElapsed {
            lastGCSweepFired = now
            stopRegistry.spawnDuty { [now, sweep = substrate.sweepStaleInFlightJobs] in
                await sweep(now)
            }
        }

        // Pool reducer (novel-token merge-back) + LIVE TAGGER SWAP — the
        // in-session learning loop. NEAR-REALTIME: considered every tick
        // (poolReduceCadenceMs default 0), fold accumulated novel-token
        // submissions from the pool directory into the writable WordClassTable
        // artifact, then atomically swap the running tagger onto the merged
        // table. Runs inline: the reducer seeds a missing artifact, reconciles
        // its version (quarantining and reseeding a mismatch from the bundled
        // table; LatticeLib S-25), then loads it before enumerating the pool.
        // An absent/empty pool returns isNoop == true because no submission
        // files were consumed or quarantined, even if the artifact was reseeded.
        // The governor does not swap on isNoop. When the novel-token pool crosses
        // the submission threshold a file lands here and the next tick merges it;
        // the reduce latency floor is the base tick (MOOTX01_BRAIN_TICK_MS).
        //
        // LIVE SWAP at the safe point: after a NON-NOOP reduce,
        // WordClassTableCache.reload(fromArtifact:) loads the same writable
        // artifact and atomically publishes it. The running tagger adopts the
        // table on its very next wordClass call — in-session, no process restart
        // (cookbook §1.3/§2.2). The swap is the LAST step after the reduce returns,
        // with no reader holding a long-lived snapshot, so it is a safe point.
        // A noop performs no swap even if the reducer reseeded the artifact;
        // isNoop counts only consumed and quarantined submission files.
        //
        // Idempotent + no-op-safe: a drained pool reduces to nothing; re-running
        // does not re-add. Errors are logged and the loop continues — a reducer
        // failure must never crash the daemon. Skipped entirely when no pool
        // paths are configured (test opt-out).
        let poolReduceElapsed = lastPoolReduceFired.map {
            now.timeIntervalSince($0) * 1000 >= Double(poolReduceCadenceMs)
        } ?? true
        var poolReduceFired = false
        var tableSwapped = false
        if poolReduceElapsed, let poolDir = poolDirectory, let tableURL = poolTableArtifactURL {
            // Bounded near-realtime drain: reduce at most poolReduceFileCap of the
            // OLDEST submissions this tick. A larger backlog drains over successive
            // ticks. The reduce runs synchronously on the tick, so an unbounded
            // pass would stall it. Skipping the reduce when over cap would never
            // shrink the pool, so the cap is what guarantees progress.
            lastPoolReduceFired = now
            poolReduceFired = true
            do {
                let result = try PoolReducer.reduce(
                    poolDirectory: poolDir,
                    tableArtifactURL: tableURL,
                    now: now,
                    maxFiles: AutonomicGovernor.poolReduceFileCap)
                if !result.isNoop {
                    logger.info("AutonomicGovernor: pool reduce merged \(result.nounsAdded) nouns + \(result.verbsAdded) verbs (consumed \(result.consumed), quarantined \(result.quarantined))")
                    // Live atomic swap at the safe point: adopt the artifact
                    // in-session only when !result.isNoop. A noop can have
                    // reseeded the artifact; the governor still skips the swap.
                    // Reload from the SAME artifact path the reducer used
                    // (`tableURL`), so the running tagger adopts that table.
                    let newVersion = WordClassTableCache.reload(fromArtifact: tableURL)
                    tableSwapped = true
                    logger.info("AutonomicGovernor: live word-class table swap → version \(newVersion)")
                }
            } catch {
                // Artifact seeding, reconciliation or loading can fail; log the
                // error and continue without swapping the running table.
                governorError("AutonomicGovernor: pool reduce skipped (\(error))")
            }
        }

        return GovernorReport(
            dreamingFired: dreamingFired,
            signalsTicked: signalsTicked,
            graphAnalyticsFired: graphAnalyticsFired,
            graphCentralityFired: graphCentralityFired,
            preferenceFired: preferenceElapsed,
            topologySnapshotFired: topologyFired,
            poolReduceFired: poolReduceFired,
            tableSwapped: tableSwapped,
            tableVersion: WordClassTableCache.version,
            gcSweepFired: gcSweepElapsed,
            hnswReclaimFired: hnswReclaimFired
        )
    }

    private func graphAnalyticsTick(now: Date) async -> Bool {
        guard lastGraphAnalyticsFired.map({ now.timeIntervalSince($0) * 1000 >= Double(graphAnalyticsIntervalMs) }) ?? true,
              let signature = await Self.gateSignature("graphAnalytics", read: substrate.topologyChangeSignature)
        else { return false }
        lastGraphAnalyticsFired = now
        if let handler = substrate.graphAnalytics, await graphAnalyticsGate.admit(signature) {
            stopRegistry.spawnDuty { [now, handler] in
                do { try await handler(now) }
                catch { governorError("AutonomicGovernor: graphAnalytics error: \(error)") }
            }
        }
        return true
    }

    private func graphCentralityTick(now: Date) async -> Bool {
        guard lastGraphCentralityFired.map({ now.timeIntervalSince($0) * 1000 >= Double(graphCentralityIntervalMs) }) ?? true,
              await Self.gateSignature("graphCentralityScan", read: substrate.topologyChangeSignature) != nil
        else { return false }
        lastGraphCentralityFired = now
        stopRegistry.spawnDuty { [now, scan = substrate.graphCentralityScan] in
            do { try await scan(now) }
            catch { governorError("AutonomicGovernor: graphCentralityScan error: \(error)") }
        }
        return true
    }

    private func topologySnapshotTick(now: Date) async -> Bool {
        guard lastTopologySnapshotFired.map({ now.timeIntervalSince($0) * 1000 >= Double(topologyCadenceMs) }) ?? true
        else { return false }
        guard let duty = substrate.topologySnapshot, await topologyGate?() ?? true else {
            lastTopologySnapshotFired = now
            return true
        }
        guard await Self.gateSignature("topologySnapshotDuty", read: substrate.topologyChangeSignature) != nil
        else { return false }
        lastTopologySnapshotFired = now
        stopRegistry.spawnDuty { [now, duty] in
            let (previousFingerprint, lastInputsReadAt) = await self.topologyStateForDuty()
            do {
                let outcome = try await duty(now, previousFingerprint, lastInputsReadAt)
                await self.recordTopologySnapshotOutcome(outcome)
            } catch {
                governorError("AutonomicGovernor: topologySnapshotDuty error: \(error)")
            }
        }
        return true
    }

    // MARK: - Caps

    /// Maximum number of live drawers scored per graph-centrality scan.
    ///
    /// Prevents per-tick O(n²) edge build on large estates.
    /// Drawers beyond the cap score 0.0 per spec C-16 ("a drawer with no
    /// structural edges has no centrality"). The cap is applied to the live
    /// drawer set sorted ascending by id, so the capped subset is stable and
    /// deterministic.
    private static let graphCentralityScanNodeCap = 10_000

    /// Maximum number of pool submissions the PoolReducer duty drains per tick.
    ///
    /// The reduce runs synchronously on the tick, so it processes at most this
    /// many of the OLDEST submissions per run; a larger backlog drains over
    /// successive ticks (bounded near-realtime drain).
    private static let poolReduceFileCap = 500

    // MARK: - Graph-centrality producer duty

    /// Compute per-drawer eigenvalue centrality for the whole estate and
    /// register it as a `GraphCache`, taking the `unionBest` / `matrixAware`
    /// recall `graph` score column from dark to live.
    ///
    /// Math ownership (I-17): this duty owns NO math. Eigenvalue centrality is
    /// the conformance-gated SubstrateML primitive surfaced by
    /// `NeuronKit.keystones`; the duty only shapes the graph and caches the
    /// scores. It is a faithful cadence wrapper of a direct `keystones` call
    /// on the same graph; the conformance gate checks that equivalence.
    ///
    /// Adjacency = drawers + tunnels + kg_facts, unit weight (the keystones
    /// model). Built by `GraphCentralityAdjacency.build`.
    ///
    /// Determinism: `now` is injected by the tick — never reads `Date()` here.
    /// The duty's only side effect is the cache registration (idempotent
    /// re-registration replaces the prior snapshot). An empty estate (no live
    /// drawers, or no edges) registers an empty cache — every `graphScore` is
    /// 0.0, identical to "no cache registered", which is correct (C-16).
    ///
    /// Reads go through the public GeniusLocusKit verb surface (`allDrawers`,
    /// `allTunnels`, `recallKGFacts`) — no LocusKit reach-around (B-1).
    ///
    /// - Parameters:
    ///   - kit:    The live GeniusLocusKit actor.
    ///   - handle: The estate to score.
    ///   - now:    Injected instant (determinism requirement).
    public static func graphCentralityScan(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        now: Date
    ) async throws {
        try await graphCentralityScan(
            substrate: .estate(kit: kit, handle: handle), now: now)
    }

    /// Runs the centrality duty over estate-bound inputs or a test substrate.
    static func graphCentralityScan(
        substrate: GovernorGraphSubstrate,
        now: Date
    ) async throws {
        try await graphCentralityScanImpl(
            substrate: substrate, now: now, nodeCap: nil, afterInputsLoaded: nil)
    }

    /// Body of `graphCentralityScan`. Internal so tests inject the substrate and
    /// reach the cap and write-window seams through `@testable import`.
    ///
    /// - Parameters:
    ///   - nodeCap: Test seam. Maximum live drawers scored in one scan; nil
    ///     applies the production cap `graphCentralityScanNodeCap`. Tests pass a
    ///     small value to exercise the cap gate without building 10 000 drawers.
    ///   - afterInputsLoaded: Test seam. Runs once every input has been read and
    ///     before the watermark is stored, so a test can land a write inside the
    ///     window the watermark must cover.
    static func graphCentralityScanImpl(
        substrate: GovernorGraphSubstrate,
        now: Date,
        nodeCap: Int? = nil,
        afterInputsLoaded: (@Sendable () async throws -> Void)? = nil
    ) async throws {
        let cap = nodeCap ?? graphCentralityScanNodeCap
        // Skip the full-estate load and O(N²) eigenvalue recompute when no topology-
        // affecting change has occurred since the last scan.
        //
        // Strategy: persist computed scores + a COMPOSITE topology-change signature
        // through the substrate metadata write. The signature is eleven
        // comma-separated counts, compared here as an opaque string, that detect:
        //   - drawer captures    (advance the audit count)
        //   - tunnel-only writes (advance the tunnel count; NO audit event written)
        //   - fact-only writes   (advance the KG-fact count; NO audit event written)
        //   - tunnel review edits (retire, endorse, contest, withdraw: change the
        //     retired, endorsed, contested, proposed, superseded or withdrawn count)
        //   - node writes        (a new node row advances the node count;
        //     tombstoning a node or reviving a chest changes the tombstoned-node count)
        // Paired opposite edits (on two different tunnels, or a node tombstoned
        // while a tombstoned chest is revived) can leave every count unchanged.
        //
        // An audit-only watermark would miss standalone tunnel and KG-fact writes
        // and node writes outside a re-bin, which write no audit event, leaving
        // centrality scores stale after them. A stored bare-Int value compares
        // unequal to the composite, so it forces one recompute.
        let savedSig = try await substrate.meta(NeuronKitManifestKey.centralityCount)
        let currentSig = try await substrate.topologyChangeSignature()

        // Composite signature probe: same signature → estate topology unchanged → skip.
        // A nil savedSig (first run) or a format-mismatched value both compare
        // unequal to currentSig, correctly triggering recompute.
        if savedSig == currentSig,
           let scoresJSON = try await substrate.meta(NeuronKitManifestKey.centralityScores),
           let scoresData = scoresJSON.data(using: .utf8),
           let cachedScores = try? JSONDecoder().decode([String: Float].self, from: scoresData),
           !cachedScores.isEmpty {
            // Topology unchanged and valid cache present — re-register and return.
            // This avoids allDrawers + allTunnels + allKGFacts + eigenvalue compute.
            await substrate.registerGraphCache(GraphCentralityCache(scores: cachedScores))
            return
        }

        // Estate changed (or first run, or cache absent): full load + recompute.
        let allDrawers = try await substrate.allDrawers()
        let tunnels = try await substrate.allTunnels()
        let facts = try await substrate.recallKGFacts()
        try await afterInputsLoaded?()

        // Cap the scan to nodeCap live drawers. Drawers beyond the cap
        // score 0.0 — correct per spec C-16
        // ("a drawer with no structural edges has no centrality"). The cap is
        // applied to live (non-tombstoned) drawers sorted ascending by id,
        // matching GraphCentralityAdjacency.build's own deterministic ordering,
        // so the capped subset is the same for the same estate state.
        let liveDrawers = allDrawers.filter { $0.tombstonedAt == nil }
            .sorted { $0.id < $1.id }
        let drawers: [Drawer]
        if liveDrawers.count > cap {
            logger.warning(
                "AutonomicGovernor.graphCentralityScan: \(liveDrawers.count) live drawers exceeds cap \(cap); scoring first \(cap)")
            drawers = Array(liveDrawers.prefix(cap))
        } else {
            drawers = liveDrawers
        }

        let graph = GraphCentralityAdjacency.build(
            drawers: drawers, tunnels: tunnels, facts: facts)

        // keystones over ALL nodes (topK = node count) gives every live
        // drawer's centrality, not just the top ranks. Empty node set ⇒
        // empty result ⇒ empty cache (C-16).
        // Estate and now are threaded from the caller so telemetry carries
        // the correct estate tag and timestamp (never read Date() here).
        let ranked = NeuronKit.keystones(
            nodeIDs: graph.nodeIDs,
            edges: graph.edges,
            topK: graph.nodeIDs.count,
            estate: substrate.estateUUID.uuidString,
            now: now)

        var scores: [String: Float] = Dictionary(minimumCapacity: ranked.count)
        for keystone in ranked {
            // NeuronKit.Keystone.centrality is Double (the SubstrateML scalar);
            // the GraphCache surface is Float. The narrowing is the documented
            // float boundary the conformance gate compares at.
            scores[keystone.id] = Float(keystone.centrality)
        }

        await substrate.registerGraphCache(GraphCentralityCache(scores: scores))

        // Persist computed scores and the PRE-load composite signature as the
        // watermark. The signature was read before the inputs were loaded, so any
        // write that landed during the load is not covered by it: the next cadence
        // sees a mismatch and recomputes. Storing a re-read taken after the compute
        // would mark such a write as seen while its row is absent from the scores.
        if let scoresData = try? JSONEncoder().encode(scores),
           let scoresJSON = String(data: scoresData, encoding: .utf8) {
            try await substrate.setMeta(NeuronKitManifestKey.centralityScores, scoresJSON)
        }
        try await substrate.setMeta(NeuronKitManifestKey.centralityCount, currentSig)
    }

    private func recordTopologySnapshotOutcome(_ outcome: TopologySnapshotDutyOutcome) {
        lastTopologyFingerprint = outcome.token.fingerprint
        topologyFingerprintLoaded = true
        if let inputsReadAt = outcome.inputsReadAt {
            lastTopologyInputsReadAt = inputsReadAt
        }
    }

    private func topologyStateForDuty() async -> (String?, Date?) {
        if !topologyFingerprintLoaded {
            topologyFingerprintLoaded = true
            if lastTopologyFingerprint == nil, let loader = topologyFingerprintLoader {
                lastTopologyFingerprint = await loader()
            }
        }
        return (lastTopologyFingerprint, lastTopologyInputsReadAt)
    }

    // MARK: - Test-facing accessors

    /// The dreaming daemon's current trigger mode. Exposed for deterministic tests
    /// that need to observe the bandit-selected mode after a cycle and conditionally
    /// assert on dreaming behavior.
    public func dreamingTriggerMode() async -> DreamingTriggerMode {
        await dreaming.currentTriggerMode()
    }
}
