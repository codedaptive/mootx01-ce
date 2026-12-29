// AutonomicGovernorTests+AutonomicLoop.swift: autonomic-loop activation: live signal
// ticks, queryable emissions, the pool reducer trigger and in-session learning.

import Testing
import Foundation
import CognitionKit
import GeniusLocusKit
import LatticeLib
import LocusKit
import NeuronKit
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
import AriaMCPTestSupport
@testable import AriaMCP

extension AutonomicGovernorTests {
    // MARK: - § Autonomic-loop activation

    /// Once a scheduler is registered for the live estate, a
    /// governor tick drives the standing-signal scheduler — `signalsTicked` is
    /// true (schedulerNotStarted does not fire on the live path) and the
    /// scheduler actually ran the registered signals (their `lastRunAt` is set).
    @Test func registeredSchedulerMakesSignalTickFireOnLivePath() async throws {
        let (kit, handle) = try await makeGovernorEstate()
        // Wire a VectorStore (resident mode always has one) and register the
        // architecture-spec §11.2 default standing signals — the bootstrap step
        // runResidentDaemon performs.
        let vectorStore = VectorStore(storage: InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)))
        await kit.registerVectorStore(vectorStore, for: handle)
        let ids = try await kit.registerDefaultStandingSignals(
            in: handle, vectorStore: vectorStore, now: Date(timeIntervalSince1970: 1))

        let governor = AutonomicGovernor(kit: kit, handle: handle, poolDirectory: nil, poolTableArtifactURL: nil)
        let report = await governor.tick(now: Date(timeIntervalSince1970: 20_000_000))

        // The live path does not benign-skip: signalsTicked is true.
        #expect(report.signalsTicked, "signalTick must succeed once a scheduler is registered")
        #expect(ids.count == GeniusLocusKit.defaultStandingSignalNames.count)
        // Every interval signal is due on first evaluation (no prior run), so the
        // scheduler ran them — lastRunAt is set on at least one.
        let reports = try await kit.signalStatus(in: handle)
        #expect(reports.contains { $0.lastRunAt != nil },
                "the scheduler must have run the registered signals on the tick")
    }

    /// A propose/associate emission dispatched by the
    /// scheduler on a governor tick is queryable afterward through signalStatus.
    /// Uses a custom diagnostic-emitting signal for a deterministic, estate-data-
    /// independent emission (the production propose/associate signals emit only
    /// when their estate scan finds candidates).
    @Test func governorTickDrivesQueryableEmission() async throws {
        let (kit, handle) = try await makeGovernorEstate()
        let emittingSpec = SignalSpec(
            name: "op3-emission-probe",
            trigger: .interval(seconds: 30),
            emit: { ctx in
                [.diagnostic(DiagnosticReport(
                    title: "op3.probe",
                    detail: "emission proof",
                    observedAt: ctx.now))]
            })
        _ = try await kit.registerStandingSignal(emittingSpec, in: handle, now: Date(timeIntervalSince1970: 1))

        let governor = AutonomicGovernor(kit: kit, handle: handle, poolDirectory: nil, poolTableArtifactURL: nil)
        let report = await governor.tick(now: Date(timeIntervalSince1970: 21_000_000))
        #expect(report.signalsTicked)

        let reports = try await kit.signalStatus(in: handle)
        let probe = reports.first { $0.name == "op3-emission-probe" }
        #expect(probe != nil)
        // The emission was applied and recorded — queryable after the tick.
        #expect((probe?.emissionCount ?? 0) >= 1,
                "the tick must drive a real, queryable emission")
        #expect(probe?.recentDiagnostics.isEmpty == false)
    }

    /// The PoolReducer trigger fires on its cadence and is no-op
    /// safe on an empty pool, and idempotent on a re-run. Drives `tick` against a
    /// temp pool dir + writable table artifact.
    @Test func poolReducerTriggerFiresAndIsNoOpSafe() async throws {
        let (kit, handle) = try await makeGovernorEstate()
        let tmp = ScratchDirectory.active
            .appendingPathComponent("op3-pool-\(UUID().uuidString)", isDirectory: true)
        let poolDir = tmp.appendingPathComponent("pool", isDirectory: true)
        try FileManager.default.createDirectory(at: poolDir, withIntermediateDirectories: true)
        let tableURL = tmp.appendingPathComponent("WordClassTable.json", isDirectory: false)
        defer { try? FileManager.default.removeItem(at: tmp) }

        // The reducer pins its version gate to the bundled table: a writable artifact of another
        // version is quarantined and reseeded, and a submission of another version is rejected.
        // Both fixtures therefore carry the bundled version.
        let bundled = try #require(WordClassTable.loadBundled())
        let seedTable = WordClassTable(
            tableVersion: bundled.tableVersion, minOSVersion: bundled.minOSVersion,
            snapshotDate: bundled.snapshotDate, nouns: bundled.nouns, verbs: bundled.verbs)
        try JSONEncoder().encode(seedTable).write(to: tableURL)

        // Cadence 0 → fires every tick. Empty pool → no-op (idempotent contract).
        let governor = AutonomicGovernor(
            kit: kit, handle: handle, poolReduceCadenceMs: 0,
            poolDirectory: poolDir, poolTableArtifactURL: tableURL)
        let r1 = await governor.tick(now: Date(timeIntervalSince1970: 22_000_000))
        #expect(r1.poolReduceFired, "pool reduce must fire on cadence 0")

        // Now seed a novel-token submission and reduce again: the token merges
        // into the writable artifact. This test asserts the MERGE (the artifact
        // contains the token + idempotence); the in-session LIVE-SWAP that makes
        // the running tagger classify it without a restart is proven separately
        // in inSessionLearningViaGovernorReduceAndSwap.
        let submission = PoolSubmission(
            tableVersion: bundled.tableVersion, platform: "test", taggerVersion: "1",
            entries: [PoolEntry(token: "flumph", tag: "NOUN")])
        try JSONEncoder().encode(submission).write(
            to: poolDir.appendingPathComponent("pool_0001.json"))
        let r2 = await governor.tick(now: Date(timeIntervalSince1970: 22_000_001))
        #expect(r2.poolReduceFired)

        // The writable artifact now contains the merged token (a fresh load would
        // classify it as a NOUN). Idempotent: a third tick with the drained pool
        // changes nothing further.
        let merged = try JSONDecoder().decode(WordClassTableShape.self,
                                              from: Data(contentsOf: tableURL))
        #expect(merged.nouns.contains("flumph"),
                "reduce must merge the novel token into the writable table")
        let r3 = await governor.tick(now: Date(timeIntervalSince1970: 22_000_002))
        #expect(r3.poolReduceFired)
        let afterDrain = try JSONDecoder().decode(WordClassTableShape.self,
                                                  from: Data(contentsOf: tableURL))
        #expect(afterDrain.nouns.sorted() == merged.nouns.sorted(),
                "re-run on a drained pool must be idempotent")
    }

    /// The trigger respects its cadence — it does NOT fire again
    /// before the cadence elapses.
    @Test func poolReducerTriggerNearRealtimeAndThrottle() async throws {
        let (kit, handle) = try await makeGovernorEstate()
        let tmp = ScratchDirectory.active
            .appendingPathComponent("op3-pool-cad-\(UUID().uuidString)", isDirectory: true)
        let poolDir = tmp.appendingPathComponent("pool", isDirectory: true)
        try FileManager.default.createDirectory(at: poolDir, withIntermediateDirectories: true)
        let tableURL = tmp.appendingPathComponent("WordClassTable.json", isDirectory: false)
        defer { try? FileManager.default.removeItem(at: tmp) }

        // NEAR-REALTIME default (cadence 0): the reduce is considered on every
        // tick. Per cookbook §2.2 the reduce latency floor is the base tick, not
        // a fixed cadence.
        let nearRealtime = AutonomicGovernor(
            kit: kit, handle: handle,
            poolDirectory: poolDir, poolTableArtifactURL: tableURL)
        let t0 = Date(timeIntervalSince1970: 23_000_000)
        #expect(await nearRealtime.tick(now: t0).poolReduceFired)
        // A tick only 1 s later STILL fires (near-realtime).
        #expect(await nearRealtime.tick(now: t0.addingTimeInterval(1)).poolReduceFired,
                "near-realtime: the reduce fires every tick, not once an hour")

        // A positive cadence sets a minimum spacing between reduces
        // (MOOTX01_POOL_REDUCE_CADENCE_SECONDS in production; load throttling
        // and test determinism): fire, then suppress an early tick, then fire
        // once the spacing elapses.
        let throttled = AutonomicGovernor(
            kit: kit, handle: handle, poolReduceCadenceMs: 3_600_000,
            poolDirectory: poolDir, poolTableArtifactURL: tableURL)
        #expect(await throttled.tick(now: t0).poolReduceFired)
        let early = await throttled.tick(now: t0.addingTimeInterval(30))
        #expect(!early.poolReduceFired, "throttled: must not re-fire before the spacing elapses")
        let due = await throttled.tick(now: t0.addingTimeInterval(3600))
        #expect(due.poolReduceFired, "throttled: must fire once the spacing has elapsed")
    }

    /// With standing signals registered and pool paths configured, one tick runs
    /// both loops: the standing-signal pump (`signalsTicked`, and the scheduler
    /// set `lastRunAt` on a registered signal) and the pool-reduce decision
    /// (`poolReduceFired`; the empty pool makes the reduce itself a no-op).
    @Test func oneTickRunsBothSignalPumpAndPoolReduce() async throws {
        let (kit, handle) = try await makeGovernorEstate()
        let vectorStore = VectorStore(storage: InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)))
        await kit.registerVectorStore(vectorStore, for: handle)
        _ = try await kit.registerDefaultStandingSignals(
            in: handle, vectorStore: vectorStore, now: Date(timeIntervalSince1970: 1))

        let tmp = ScratchDirectory.active
            .appendingPathComponent("op3-pool-both-\(UUID().uuidString)", isDirectory: true)
        let poolDir = tmp.appendingPathComponent("pool", isDirectory: true)
        try FileManager.default.createDirectory(at: poolDir, withIntermediateDirectories: true)
        let tableURL = tmp.appendingPathComponent("WordClassTable.json", isDirectory: false)
        defer { try? FileManager.default.removeItem(at: tmp) }

        let governor = AutonomicGovernor(
            kit: kit, handle: handle, poolReduceCadenceMs: 0,
            poolDirectory: poolDir, poolTableArtifactURL: tableURL)
        let report = await governor.tick(now: Date(timeIntervalSince1970: 24_000_000))

        #expect(report.signalsTicked, "the tick must pump the standing signals")
        #expect(report.poolReduceFired, "the same tick must run the pool-reduce decision")
        // Every interval signal is due on first evaluation, so the scheduler ran
        // at least one of them on this tick.
        let reports = try await kit.signalStatus(in: handle)
        #expect(reports.contains { $0.lastRunAt != nil },
                "the scheduler must have run the registered signals on the tick")
    }

    /// IN-SESSION LEARNING (the proof that matters): in ONE running process, a
    /// novel-token pool submission is reduced near-realtime on a governor tick,
    /// the running word-class table is LIVE-SWAPPED at the post-reduce safe
    /// point, and the SAME live tagger then classifies the novel token from the
    /// table — WITHOUT a process restart. Distinct from the cross-reload
    /// foundation test.
    @Test func inSessionLearningViaGovernorReduceAndSwap() async throws {
        let (kit, handle) = try await makeGovernorEstate()
        let tmp = ScratchDirectory.active
            .appendingPathComponent("op3-insession-\(UUID().uuidString)", isDirectory: true)
        let poolDir = tmp.appendingPathComponent("pool", isDirectory: true)
        try FileManager.default.createDirectory(at: poolDir, withIntermediateDirectories: true)
        let tableURL = tmp.appendingPathComponent("WordClassTable.json", isDirectory: false)
        defer { try? FileManager.default.removeItem(at: tmp) }

        // A digit-bearing novel token: the live tagger returns .other for it
        // before learning (not in the table; HMM/Apple does not tag a
        // digit-bearing token as a noun). Using the bundled table_version so the
        // reducer accepts the submission.
        let bundled = try #require(WordClassTable.loadBundled())
        let novel = "zq8xlexeme"
        #expect(LatticeLib.wordClass(novel) != .noun,
                "precondition: the novel token must not be a table noun before learning")

        // Seed the writable artifact from the bundled table so the reducer merges
        // into a valid base, then drop a novel-token submission into the pool.
        let seed = WordClassTable(
            tableVersion: bundled.tableVersion, minOSVersion: bundled.minOSVersion,
            snapshotDate: bundled.snapshotDate, nouns: bundled.nouns, verbs: bundled.verbs)
        try JSONEncoder().encode(seed).write(to: tableURL)
        let submission = PoolSubmission(
            tableVersion: bundled.tableVersion, platform: "test", taggerVersion: "1",
            entries: [PoolEntry(token: novel, tag: "NOUN")])
        try JSONEncoder().encode(submission).write(
            to: poolDir.appendingPathComponent("pool_insession.json"))

        // Near-realtime reduce (cadence 0) + live swap on the tick.
        let governor = AutonomicGovernor(
            kit: kit, handle: handle, poolReduceCadenceMs: 0,
            poolDirectory: poolDir, poolTableArtifactURL: tableURL)
        let versionBefore = WordClassTableCache.version
        let report = await governor.tick(now: Date(timeIntervalSince1970: 25_000_000))

        #expect(report.poolReduceFired)
        #expect(report.tableSwapped, "a non-noop reduce must live-swap the running table")
        #expect(report.tableVersion == versionBefore + 1, "the live swap must advance the version")

        // THE PROOF: the SAME live tagger now classifies the token from the
        // table — learned in-session, no restart.
        #expect(LatticeLib.wordClass(novel) == .noun,
                "in-session: the running tagger must classify the merged token from the live-swapped table")

        // Restore the bundled seed so other suites see a clean table.
        WordClassTableCache.swap(WordClassTable.loadBundled())
    }
}

// MARK: - Test helper types

/// Minimal decoder for the writable WordClassTable artifact.
private struct WordClassTableShape: Decodable {
    let nouns: [String]
    let verbs: [String]
}
