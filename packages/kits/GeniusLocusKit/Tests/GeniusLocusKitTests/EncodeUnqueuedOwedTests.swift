// EncodeUnqueuedOwedTests.swift
//
// A drawer is never left unindexed and unqueued, and the drain status never
// reads idle while one is. Covers, on a durable (SQLite) estate whose encode
// drain is held off by a foreign DrainLease so the queue contents are exactly
// what the test enqueued:
//
//   • `encodeUnqueuedOwed` / the `corpus_encode` lane count drawers with no
//     index state and no job (the queue depth alone reads zero for them).
//   • `reindexMissing(among:)` queues only the drawers it is given, and a
//     second call does not queue a drawer a live job already covers.
//   • The sweep's wait on the encode queue ends on a stall instead of hanging
//     when nobody is draining.
//   • Jobs a killed claimant left in flight ("cur") are reclaimed on restart
//     and the drawers are indexed.
//
// Rust twins: encode_unqueued_owed_tests.rs (GLK) and the interface_tools
// `wait_for_encode_idle` unit test.

import Testing
import Foundation
import LocusKit
@testable import CorpusKit
import QueueKit
import PersistenceKit
import PersistenceKitSQLite
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

@Suite(
    "encode: unqueued owed drawers, scoped sweeps, killed claimants",
    .enabled(
        if: ProcessInfo.processInfo.environment["GLK_LATENCY_TESTS"] == "1",
        "Drain-barrier suite: its wall-clock drain windows cannot hold while the full suite saturates every core; run in make test's isolated latency pass or GLK_LATENCY_TESTS=1 make test-one with --filter EncodeUnqueuedOwedTests"))
struct EncodeUnqueuedOwedTests {
    private static let captureNow = Date(timeIntervalSince1970: 1_709_618_828)

    private let owner = OwnerCredentials(ownerIdentifier: "encode-unqueued-owed-tests")

    private func frame(_ content: String) -> CaptureFrame {
        CaptureFrame(
            content: content, channel: .typed, room: "encode-unqueued-owed-tests",
            latticeAnchor: .udc("000"), addedBy: "encode-unqueued-owed-tests",
            embeddingModelID: "test-model-v1")
    }

    private func corpusEncode(_ kit: GeniusLocusKit, _ handle: EstateHandle) async throws -> DrainStatus {
        let statuses = try await kit.drainStatuses(handle, now: Date())
        return try #require(statuses.first { $0.name == DrainStatus.corpusEncodeName })
    }

    @Test
    func unqueuedDrawersAreOwedScopedSweepsQueueOnlyTheirOwnAndAKilledClaimantIsReclaimed() async throws {
        // Dedicated directory: the encode drain lease is a per-directory file.
        let dir = FileManager.default.temporaryDirectory
            .appendingPathComponent("glk-unqueued-owed-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let url = dir.appendingPathComponent("estate.sqlite")

        // A foreign drainer holds the encode lease for the whole first phase,
        // so this estate's worker never claims what the test enqueues. Its
        // heartbeat runs off the Swift cooperative pool, from a
        // DispatchSourceTimer on its own queue. A real foreign drainer is
        // another process whose heartbeat does not depend on this process's
        // pool. A reader judges freshness by its own 15 s TTL. A heartbeat Task
        // on the cooperative pool can go unscheduled for longer than that while
        // the parallel suite saturates the pool; the estate's worker would then
        // rightly take the lease and drain the jobs this test asserts on.
        let foreignLease = DrainLease(
            directory: dir, stream: "encode", instanceToken: "owed-foreign-drainer")
        #expect(foreignLease.tryAcquire(now: Date()))
        let foreignHeartbeat = ForeignDrainerHeartbeat(lease: foreignLease)
        // Stops the heartbeat on an early throw too. The normal path joins it
        // with stop() below; cancel() is idempotent, so this is a no-op after it.
        defer { foreignHeartbeat.cancel() }

        let kit = GeniusLocusKit()
        await kit.setReindexStallWindow(1)
        let newDatabase = try newEstateDatabase(at: url)
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url)))
        let params = EstateProvisionParams(
            estateName: "Encode Unqueued Owed Estate", kind: .glk,
            zoomWindowLow: 1, zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork",
            syncMode: .none, lifetime: .ephemeral)
        let handle = try await kit.provision(
            newDatabase: newDatabase, storage: storage, owner: owner, params: params, embeddingModels: [.deterministic], now: Self.captureNow)

        // Row-only bulk capture (no encode hook), the way an import writes.
        // Four drawers: two belong to "this call", two to another.
        let written = try await kit.captureBatch(handle, [
            frame("Zirconium tube anneal schedule for the Geneva furnace."),
            frame("Hafnium control rod inventory at the Meyrin site."),
            frame("Niobium alloy tensile results from the Basel lab."),
            frame("Tantalum capacitor lot traced to the Zurich supplier."),
        ], now: Self.captureNow)
        let mine = Set(written.prefix(2).map(\.id))
        let all = Set(written.map(\.id))

        // (C) No job covers any of them, yet the lane is owed: pending is the
        // queue depth (0) plus the unqueued drawers, and it reads as draining.
        let owedBefore = try await kit.encodeUnqueuedOwed(handle)
        #expect(owedBefore >= all.count, "every captured drawer is owed an index; got \(owedBefore)")
        let before = try await corpusEncode(kit, handle)
        #expect(before.pending == owedBefore, "lane pending is the unqueued count while the queue is empty")
        #expect(before.isDraining)
        let beforeStatuses = try await kit.drainStatuses(handle, now: Date())
        #expect(!DrainStatus.encodeSettled(beforeStatuses),
            "a finisher keyed on the encode lane must not settle with drawers unindexed and unqueued")

        // (A) A sweep scoped to this call's drawers queues exactly those. The
        // lease is foreign, so nothing drains: the wait ends on the stall.
        let started = Date()
        let queuedMine = try await kit.reindexMissing(
            handle: handle, now: Date(), retrainTail: false, among: mine)
        #expect(queuedMine == mine.count)
        #expect(Date().timeIntervalSince(started) < 30, "an undrained queue must not hang the sweep")
        let corpus = try #require(await kit.corpusKits[handle])
        #expect(try await corpus.liveEncodeContentIDs() == mine,
            "only the scoped drawers have jobs")

        // (D) The same scoped sweep again queues nothing: live jobs cover them.
        let again = try await kit.reindexMissing(
            handle: handle, now: Date(), retrainTail: false, among: mine)
        #expect(again == 0, "a drawer that already has a live job is not queued twice")
        let depth = try await corpus.ingestQueueDepth()
        #expect(depth.pending == mine.count)

        // (B2) The unscoped sweep queues the rest (not the two already live).
        let rest = try await kit.reindexMissing(
            handle: handle, now: Date(), retrainTail: false, among: all)
        #expect(rest == all.count - mine.count)
        #expect(try await corpus.liveEncodeContentIDs().isSuperset(of: all))

        // The lane now counts the queued jobs as pending, the unqueued as 0
        // for the captured drawers.
        let owedAfter = try await kit.encodeUnqueuedOwed(handle)
        #expect(owedBefore - owedAfter == all.count)

        // A claimant is killed with the jobs in flight: claim them as "cur"
        // and close without replying.
        let queue = try #require(await corpus.ingestQueue)
        let claimed = try await queue.drain(stream: CorpusContentEngine.encodeStreamID, limit: 100_000)
        #expect(claimed.count == all.count)
        try await kit.close(handle)
        // Joined before the release: no heartbeat write can land after it.
        await foreignHeartbeat.stop()
        foreignLease.release()

        // Restart: the new process acquires the lease, reclaims the orphaned
        // claims, and indexes the drawers.
        let kit2 = GeniusLocusKit()
        let storage2 = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url)))
        let handle2 = try await kit2.open(
            storage: storage2, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: Self.captureNow)
        try await kit2.wireGLKSubstores(
            for: handle2, backingStorage: storage2, embeddingModels: [.deterministic],
            now: Self.captureNow)
        try await kit2.awaitEncodeDrain(for: handle2, timeout: .seconds(60))
        let corpus2 = try #require(await kit2.corpusKits[handle2])
        let indexed = try await corpus2.indexedSourceIDs()
        #expect(all.isSubset(of: indexed), "the killed claimant's drawers are indexed after restart")
        let depth2 = try await corpus2.ingestQueueDepth()
        #expect(depth2.pending == 0 && depth2.inFlight == 0)
        try await kit2.close(handle2)
    }
}

/// The foreign drainer's lease heartbeat. It refreshes the DrainLease from a
/// DispatchSourceTimer on its own serial queue, so the refresh runs on a GCD
/// thread and does not wait for the Swift cooperative pool.
private final class ForeignDrainerHeartbeat: @unchecked Sendable {
    private let queue: DispatchQueue
    private let timer: DispatchSourceTimer

    init(lease: DrainLease) {
        let queue = DispatchQueue(label: "owed-foreign-drainer-heartbeat")
        self.queue = queue
        timer = DispatchSource.makeTimerSource(queue: queue)
        timer.schedule(deadline: .now(), repeating: .seconds(1))
        timer.setEventHandler { lease.heartbeat(now: Date()) }
        timer.resume()
    }

    /// Stops the heartbeat and returns once no beat can land. Cancelling the
    /// timer prevents any new beat. The queue is serial, so the block submitted
    /// after the cancel runs only once a beat already in flight has finished.
    /// The caller suspends while it waits and does not block a cooperative thread.
    func stop() async {
        timer.cancel()
        await withCheckedContinuation { (joined: CheckedContinuation<Void, Never>) in
            queue.async { joined.resume() }
        }
    }

    /// Cancels without waiting, for the early-throw path. A beat already in
    /// flight may still finish after this returns.
    func cancel() {
        timer.cancel()
    }
}
