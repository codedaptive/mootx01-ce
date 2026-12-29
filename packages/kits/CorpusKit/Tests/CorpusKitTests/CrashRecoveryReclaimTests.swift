// CrashRecoveryReclaimTests.swift
//
// Tests for on-mount crash-recovery GC in the
// CorpusKit encode drain loop.
//
// Success criteria:
//   1. Orphaned cur reclaim on mount: cur rows for the encode stream are reset
//      to new (and subsequently drained) after the prior drainer's lease is stale.
//   2. Live-drainer anti-yank (negative): when a fresh lease is held by another
//      drainer, mounting a second Corpus does NOT reclaim that stream's cur rows.
//   3. Re-entry reclaim: a drainer that stood by behind a live peer reclaims the
//      peer's killed claim when it takes the lease back, once per holding entry.
//      Driven through CorpusContentEngine and its DEBUG-only lease observer.
//   4. Drain barrier commit: awaitIngestDrain returns only after the terminal
//      cur -> done completion has committed, read through an independent connection.
//
// Reclaim tests use on-disk SQLite estates in the test case's scratch directory.
// Barrier tests use in-memory estates: commit-visibility fixtures open SQLite queues
// through independent connections; the busy-claim fixture uses an in-memory queue.

import CorpusKitTestSupport
import Foundation
#if canImport(Darwin)
import Darwin
#elseif canImport(Glibc)
import Glibc
#endif
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import QueueKit
import SubstrateTypes
import Synchronization
import Testing

@testable import CorpusKit

// ─── Suite ──────────────────────────────────────────────────────────────────

@Suite("Corpus crash-recovery reclaim", .serialized, .scratchDirectory)
struct CrashRecoveryReclaimTests {

    /// INTERFACE:3437-3442; Rust twin `crash_recovery_reclaim_tests/live_drainer.rs` drop idempotency.
    @Test func repeatedDropReleasesQueuesAndAllowsRemount() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let (storage, estateDir) = try await runBlockingTestWork { try makeScratchStorageWithDir() }
            defer { try? FileManager.default.removeItem(at: estateDir) }
            let corpus = try await Corpus(storage: storage)
            let lease = estateDir.appendingPathComponent("encode.drain.lease")
            let importLease = estateDir.appendingPathComponent("import.drain.lease")
            try await corpus.mountIngestQueue()
            let clock = ContinuousClock()
            let deadline = clock.now.advanced(by: .seconds(5))
            while !FileManager.default.fileExists(atPath: lease.path) && clock.now < deadline {
                await Task.yield()
            }
            let acquired = FileManager.default.fileExists(atPath: lease.path)
            for _ in 0..<2 {
                await corpus.dropIngestQueue()
                #expect(await corpus.ingestQueue == nil)
                #expect(await corpus.importQueue == nil)
                #expect(try await corpus.ingestQueueDepth() == (pending: 0, inFlight: 0))
                #expect(!FileManager.default.fileExists(atPath: lease.path))
                #expect(!FileManager.default.fileExists(atPath: importLease.path))
            }
            try #require(acquired, "the worker must acquire its lease before teardown")
            try await corpus.mountIngestQueue()
            try await corpus.enqueueIngest("vanadium steel heat treatment", sourceID: "remount", now: Self.fixedNow)
            try await corpus.awaitIngestDrain()
            try await corpus.publishVectorIndex()
            #expect(try await !corpus.recall("vanadium steel", limit: 5, now: Self.fixedNow).isEmpty)
            await corpus.dropIngestQueue()
        }
    }

    // MARK: 1. Orphaned cur reclaim on mount

    /// Simulate a crashed drainer:
    ///   (a) create a corpus, mount its queue, enqueue a job, drain it to "cur",
    ///   (b) drop the first queue WITHOUT completing the job (orphan the cur row),
    ///   (c) replace the lease with a stale one (simulating a crash),
    ///   (d) mount a fresh corpus on the same estate,
    ///   (e) verify the orphaned cur row is reclaimed and eventually ingested.
    @Test("orphaned cur jobs are reclaimed when prior lease is stale")
    func orphanedCurReclaimedOnMount() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let (storage, estateDir) = try await runBlockingTestWork { try makeScratchStorageWithDir() }
            defer { try? FileManager.default.removeItem(at: estateDir) }

            // ── Phase 1: enqueue a job and orphan it in "cur" ──────────────

            // Keep the background worker off the frontier so the explicit claim
            // below leaves a real orphan rather than racing a completed ingest.
            let peer = DrainLease(directory: estateDir, stream: "encode",
                                  instanceToken: "orphan-claim-peer")
            try #require(peer.tryAcquire(now: Date().addingTimeInterval(3600)))
            defer { peer.release() }
            let corpus1 = try await Corpus(storage: storage)
            try await corpus1.mountIngestQueue()
            try await corpus1.enqueueIngest(
                "vanadium steel alloy heat treatment",
                sourceID: "orphan-doc", now: Self.fixedNow)

            // Claim completion is the event: the job is durably in flight before
            // the stale lease and mount-recovery phases begin.
            let queue = try #require(await corpus1.ingestQueue)
            let claimed = try await queue.drain(stream: StreamID(rawValue: "encode"), limit: 1)
            try #require(claimed.count == 1)

            // Stop the worker before releasing the peer, leaving the claim orphaned.
            await corpus1.dropIngestQueue()
            peer.release()
            // The next mount sees a dead drainer without waiting out the 15 s TTL.
            try writeStaleEncodeLease(in: estateDir)

            // ── Phase 2: fresh corpus mounts, sees stale lease, reclaims ───

            // Corpus2 uses the SAME SQLite estate (same storage). On mount, its
            // drain loop will see the stale lease, acquire it, call reclaimInFlight,
            // and then drain + encode the orphaned job.
            let corpus2 = try await Corpus(storage: storage)
            let subscriptions = AsyncStream<Result<AsyncStream<TableChange>, any Error>>.makeStream()
            // Subscribe on the new worker's connection before its first terminal reply.
            // A different connection's observer does not see this worker's commits.
            await corpus2.setOnEncoded { [weak corpus2] _, _ in
                guard let corpus2 else { subscriptions.continuation.finish(); return }
                do {
                    let queue = try #require(await corpus2.ingestQueue)
                    subscriptions.continuation.yield(.success(try queueTerminalEvents(queue)))
                } catch {
                    subscriptions.continuation.yield(.failure(error))
                }
                subscriptions.continuation.finish()
            }
            try await corpus2.mountIngestQueue()

            try await awaitDrainEvent {
                var iterator = subscriptions.stream.makeAsyncIterator()
                let subscription = try #require(await iterator.next())
                try await awaitTerminalJobs(subscription.get(), stream: CorpusContentEngine.encodeStreamID)
            }
            await corpus2.setOnEncoded(nil)
            try await corpus2.publishVectorIndex()

            // Verify the job was re-ingested and is now recallable.
            let hits = try await corpus2.recall(
                "vanadium steel heat treatment", limit: 5, now: Self.fixedNow)
            #expect(!hits.isEmpty,
                "reclaimed orphaned job must be ingested and recallable by corpus2")

            await corpus2.dropIngestQueue()
        }
    }
}
