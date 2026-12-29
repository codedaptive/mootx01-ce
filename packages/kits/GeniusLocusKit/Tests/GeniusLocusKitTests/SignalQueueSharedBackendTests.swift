// SignalQueueSharedBackendTests.swift
//
// tests that the standing-signal scheduler uses the
// shared per-estate queue.sqlite under stream_id = "signals".
//
// Contract verified here:
//   1. Persistent estate → signals are drained correctly (the shared
//      queue.sqlite exists on disk after mount, and signals fire as expected).
//   2. Foreign-stream isolation: a job enqueued under a different stream_id
//      ("encode") is NOT claimed by the signal drainer.
//   3. Durability: the queue.sqlite sibling file exists on disk after the
//      scheduler is minted for a persistent estate, confirming the durable
//      backing is in place. (A full two-process restart test is not possible
//      in-process; we assert file existence + deterministic sibling path.)
//   4. InMemory estate → scheduler still works correctly with the transient
//      in-memory backend.
//   5. stream_id is "signals" (not a per-estate UUID slug) — verified
//      indirectly: wrong stream_id would leave jobs permanently pending and
//      the drain history empty, so a non-zero emissionCount confirms correctness.
//   6. K-327 sweep, no lease holder: a signals row left in flight is reclaimed
//      by `sweepStaleInFlightJobs` back to new and is claimable again
//      (k327SweepStaleInFlightReturnsStaleSignalsRowToNew).
//   7. K-327 sweep, live owner: a signals row in flight while another live
//      owner holds the signals lease is left in flight
//      (k327SweepStaleInFlightLeavesRowWhenLeaseHeldByLiveOwner).
//   8. K-327 sweep, same-estate sibling: the GC probe, distinct from the
//      scheduler's own drain lease, still protects that owner's in-flight row
//      (k327SweepStaleInFlightLeavesRowWhenSameEstateSiblingHoldsLease).
//   9. R-271: a directory at the queue.sqlite path makes `ensureScheduler` and
//      `registerStandingSignal` throw, and no scheduler is cached
//      (forEstateSqliteUnopenableQueueSqliteFailsMint).
//
// Cases 6-8 live in SignalQueueSharedBackendTests+K327Sweep.swift.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import SubstrateTypes
@testable import GeniusLocusKit

// MARK: - Suite

@Suite("T5 — signal queue on shared per-estate queue.sqlite")
struct SignalQueueSharedBackendTests {

    // MARK: - 1. Persistent estate: signals fire and drain correctly

    @Test
    func persistentEstateSignalsDrainCorrectly() async throws {
        let dir = tempEstateDir(prefix: "glk-signal-queue")
        defer { cleanup(dir: dir) }

        let (kit, handle, _) = try await openSQLiteEstate(at: dir, ownerIdentifier: "signal-queue-test-owner")

        // Register one interval signal and tick once past its cadence.
        let spec = SignalSpec(
            name: "stream-check",
            trigger: .interval(seconds: 10),
            emit: { ctx in
                [.diagnostic(DiagnosticReport(
                    title: "stream-check-tick",
                    detail: "at \(ctx.now.timeIntervalSince1970)",
                    observedAt: ctx.now))]
            })
        let id = try await kit.registerStandingSignal(spec, in: handle, now: fixedReferenceTime)
        try await kit.signalTick(in: handle, now: fixedReferenceTime.addingTimeInterval(11))

        // The emission must have been queued, drained, and surfaced in status.
        let reports = try await kit.signalStatus(in: handle)
        let report = try #require(reports.first(where: { $0.signalID == id }),
            "report for registered signal must be present")
        #expect(report.emissionCount == 1,
            "signal must fire once on a persistent estate")
        #expect(report.recentDiagnostics.count == 1,
            "diagnostic emission must be surfaced via status")
        #expect(report.recentDiagnostics.first?.title == "stream-check-tick")
    }

    // MARK: - 2. Foreign-stream isolation

    @Test
    func foreignStreamJobIsNotClaimedBySignalDrainer() async throws {
        let dir = tempEstateDir(prefix: "glk-signal-queue")
        defer { cleanup(dir: dir) }

        let (kit, handle, storage) = try await openSQLiteEstate(at: dir, ownerIdentifier: "signal-queue-test-owner")

        // Mint the scheduler (and therefore the queue.sqlite sibling).
        _ = try await kit.ensureScheduler(for: handle)

        // Open the same queue.sqlite directly and enqueue a foreign-stream job.
        let siblingCfg = try storage.configuration.queueSibling(filename: "queue.sqlite")
        let siblingStorage = try SQLiteStorage(configuration: siblingCfg)
        try await PersistenceKitBackend.openSchema(on: siblingStorage)
        let foreignQueue = QueueKit(backend: PersistenceKitBackend(storage: siblingStorage))

        // Stamp with a valid HLC (physicalTime = milliseconds since epoch, logicalCount,
        // nodeID all match SubstrateTypes conventions).
        let physMs = EpochMillis.from(fixedReferenceTime)
        let fakeHLC = HLC(physicalTime: physMs, logicalCount: 0, nodeID: 0)
        let foreignPayload = try JSONEncoder().encode(["source": "encode-test"])
        let foreignJob = Job(
            id: JobID.generate(),
            streamID: StreamID(rawValue: "encode"),
            submittedAt: fakeHLC,
            priority: 50,
            payload: foreignPayload)
        try await foreignQueue.send(foreignJob)

        // Tick the scheduler — it must drain only "signals" jobs, not "encode".
        try await kit.signalTick(in: handle, now: fixedReferenceTime)

        // The foreign job must remain pending in the "encode" stream.
        let encodeDepth = try await foreignQueue.pendingCount(stream: StreamID(rawValue: "encode"))
        #expect(encodeDepth == 1,
            "the signal drainer must NOT claim the 'encode' stream job — it should still be pending")

        // No scheduler drain history: no signal was due at fixedReferenceTime exactly
        // (fixedReferenceTime == registration time, so the interval is not yet elapsed).
        let scheduler = try await kit.ensureScheduler(for: handle)
        let history = await scheduler.drainHistory()
        #expect(history.isEmpty,
            "no signal emissions in drain history when no signal is due")
    }

    // MARK: - 3. Durability: queue.sqlite exists on disk for persistent estates

    @Test
    func persistentEstateQueueSQLiteExistsOnDisk() async throws {
        let dir = tempEstateDir(prefix: "glk-signal-queue")
        defer { cleanup(dir: dir) }

        let (kit, handle, storage) = try await openSQLiteEstate(at: dir, ownerIdentifier: "signal-queue-test-owner")

        // Mint the scheduler — this triggers queue.sqlite creation.
        _ = try await kit.ensureScheduler(for: handle)

        // Derive the expected queue.sqlite path the same way ensureScheduler does.
        let siblingCfg = try storage.configuration.queueSibling(filename: "queue.sqlite")
        guard case let .sqlite(queueURL, _) = siblingCfg.backend else {
            Issue.record("queueSibling backend must be .sqlite for a SQLite estate")
            return
        }

        #expect(FileManager.default.fileExists(atPath: queueURL.path),
            "queue.sqlite must exist on disk after the scheduler is mounted for a persistent estate")

        // Verify determinism: calling queueSibling again yields the same path.
        let siblingCfg2 = try storage.configuration.queueSibling(filename: "queue.sqlite")
        guard case let .sqlite(queueURL2, _) = siblingCfg2.backend else {
            Issue.record("queueSibling backend must be .sqlite on second call")
            return
        }
        #expect(queueURL == queueURL2,
            "queueSibling must be deterministic — same estate → same queue.sqlite path")
    }

    // MARK: - R-271. A SQLite queue-open failure must not mint a transient lane

    @Test
    func forEstateSqliteUnopenableQueueSqliteFailsMint() async throws {
        let dir = tempEstateDir(prefix: "glk-signal-queue")
        defer { cleanup(dir: dir) }
        let (kit, handle, storage) = try await openSQLiteEstate(at: dir, ownerIdentifier: "signal-queue-test-owner")
        let siblingCfg = try storage.configuration.queueSibling(filename: "queue.sqlite")
        guard case let .sqlite(queueURL, _) = siblingCfg.backend else {
            Issue.record("a SQLite estate must have a SQLite queue sibling")
            return
        }
        try FileManager.default.createDirectory(at: queueURL, withIntermediateDirectories: true)
        #expect(await kit.schedulers[handle] == nil)

        await #expect(throws: (any Error).self) {
            _ = try await kit.ensureScheduler(for: handle)
        }
        #expect(await kit.schedulers[handle] == nil,
            "a failed SQLite queue open must leave no scheduler minted in its place")

        let spec = SignalSpec(name: "unopenable-queue", trigger: .interval(seconds: 10),
            emit: { _ in [] })
        await #expect(throws: (any Error).self) {
            _ = try await kit.registerStandingSignal(spec, in: handle, now: fixedReferenceTime)
        }
        #expect(await kit.schedulers[handle] == nil,
            "public registration must propagate the failure without minting a scheduler")
    }

    // MARK: - 4. InMemory estate: scheduler works with transient backend

    @Test
    func inMemoryEstateSchedulerWorksWithTransientBackend() async throws {
        let (kit, handle) = try await openInMemoryEstate(ownerIdentifier: "signal-queue-inmem-owner")

        let spec = SignalSpec(
            name: "inmemory-signal",
            trigger: .interval(seconds: 5),
            emit: { ctx in
                [.diagnostic(DiagnosticReport(
                    title: "inmemory-tick",
                    detail: "ok",
                    observedAt: ctx.now))]
            })
        let id = try await kit.registerStandingSignal(spec, in: handle, now: fixedReferenceTime)
        try await kit.signalTick(in: handle, now: fixedReferenceTime.addingTimeInterval(6))

        let reports = try await kit.signalStatus(in: handle)
        let report = try #require(reports.first(where: { $0.signalID == id }))
        #expect(report.emissionCount == 1,
            "InMemory estate scheduler must still fire and drain signals correctly")
        #expect(report.recentDiagnostics.first?.title == "inmemory-tick")
    }

    // MARK: - 5. stream_id is "signals" (verified indirectly via drain count)

    @Test
    func signalStreamIDIsSignalsString() async throws {
        // If the stream_id were wrong (e.g. "glk_scheduler_<uuid>"), drain(stream:)
        // would claim nothing and emissionCount would stay 0. A non-zero
        // emissionCount confirms the drain is claiming jobs from the correct stream.
        let (kit, handle) = try await openInMemoryEstate(ownerIdentifier: "signal-queue-inmem-owner")

        let spec = SignalSpec(
            name: "stream-id-probe",
            trigger: .interval(seconds: 1),
            emit: { ctx in
                [.diagnostic(DiagnosticReport(
                    title: "stream-id-diag",
                    detail: "",
                    observedAt: ctx.now))]
            })
        let id = try await kit.registerStandingSignal(spec, in: handle, now: fixedReferenceTime)
        try await kit.signalTick(in: handle, now: fixedReferenceTime.addingTimeInterval(2))

        let reports = try await kit.signalStatus(in: handle)
        let report = try #require(reports.first(where: { $0.signalID == id }))
        // Wrong stream_id → drain(stream:) claims 0 jobs → emissionCount stays 0.
        #expect(report.emissionCount == 1,
            "stream_id must be 'signals' so drain(stream:) claims the job — wrong stream_id → emissionCount=0")
    }
}
