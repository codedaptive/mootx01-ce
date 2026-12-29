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

extension CrashRecoveryReclaimTests {
    // MARK: 2c. Drain barrier waits for the terminal commit

    /// `awaitIngestDrain` returns only after the terminal cur -> done completion has committed
    /// (CORPUSKIT_SPEC B-31; S-267). The terminal transaction is held open before COMMIT. Through
    /// the queue's own connection the job already reads as done, while an independent connection
    /// still reads it in flight. Both premises are read directly before the barrier is invoked.
    ///
    /// The barrier is then invoked with a zero window while the commit is still held. It must not
    /// succeed: no progress can be observed while the completion is uncommitted, so the no-progress
    /// window expires at once. The call's own return is the verdict, with no timed negative check.
    /// After release the drain joins, and a new barrier call must succeed. Then the independent
    /// connection reads no in-flight job, and BM25 returns the canonical ID.
    ///
    /// The hold-arrival wait has a failure-only bound. Joining the drain signals its
    /// completion; the post-commit barrier then uses a zero window on the empty queue.
    /// The held-commit assertion uses the zero-window result, not elapsed time.
    @Test("awaitIngestDrain waits for the terminal commit")
    func awaitDrainWaitsForTerminalCommit() async throws {
        let dir = TestScratch.directory
            .appendingPathComponent("corpuskit-barrier-commit-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }

        // Estate in memory. The queue is a real SQLite file, opened below.
        let estate = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await migrateStandaloneProfile(estate)
        let source = CorpusDocumentStore(storage: estate)
        let now = Date(timeIntervalSinceReferenceDate: 1_500_000)
        let record = try await source.put("barrier commit fixture text", id: "barrier-commit", now: now)
        let engine = try await CorpusContentEngine(
            storage: estate,
            configuration: try CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent),
            source: source, models: [.deterministic])

        // Two connections to one queue file: the engine's (held) and an independent peer.
        let queueConfiguration = EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: dir.appendingPathComponent("queue.sqlite"), busyTimeout: 5.0))
        let queueFile = try SQLiteStorage(configuration: queueConfiguration)
        try await PersistenceKitBackend.openSchema(on: queueFile)
        let peerFile = try SQLiteStorage(configuration: queueConfiguration)
        try await PersistenceKitBackend.openSchema(on: peerFile)
        let peer = PersistenceKitBackend(storage: peerFile)

        let gate = BarrierCommitGate()
        let queue = QueueKit(backend: PersistenceKitBackend(
            storage: BarrierCommitStorage(inner: queueFile, gate: gate)))
        try await engine._testInstallBarrierCommitQueue(queue, committedOn: queueFile)
        try await engine.enqueueChange(
            .upsert(id: record.id, revision: record.revision, digest: record.digest),
            cursor: nil, writeInstant: now)

        // The drain pass runs by hand. It parks inside the terminal completion.
        let drain = Task { () -> String? in
            do {
                _ = try await engine.drainContentPassOnce()
                return nil
            } catch {
                return String(describing: error)
            }
        }
        var zeroWindowFailure: (any Error)?
        var peerAtZeroWindowReturn: Int?
        var failure: (any Error)?
        do {
            let held = await gate.awaitEvent(.terminalHeld, within: .seconds(30))
            try #require(held, "the terminal completion must reach its held commit")

            // Premises, read directly before the barrier is invoked.
            let depth = try await engine.ingestQueueDepth()
            #expect(depth.pending == 0 && depth.inFlight == 0,
                    "premise: the queue connection must read no outstanding job while the commit is held")
            #expect(try await peer.inFlight().count == 1,
                    "premise: the independent connection must still read the job in flight")

            // The barrier with a zero window, invoked while the commit is still held.
            do {
                try await engine.awaitIngestDrain(timeout: .zero)
            } catch {
                zeroWindowFailure = error
            }
            peerAtZeroWindowReturn = try await peer.inFlight().count
        } catch {
            failure = error
        }

        // Release the hold, then join the drain pass, even after a failed expectation.
        gate.release()
        let drainError = await drain.value
        if let failure {
            await engine.dropIngestQueue()
            throw failure
        }

        let zeroWindowTimedOut: Bool
        if case .drainTimeout? = zeroWindowFailure as? CorpusKitError {
            zeroWindowTimedOut = true
        } else {
            zeroWindowTimedOut = false
        }
        #expect(zeroWindowTimedOut,
                "awaitIngestDrain must throw CorpusKitError.drainTimeout on a zero window while the commit is held; got \(String(describing: zeroWindowFailure)), independent in-flight count at return: \(String(describing: peerAtZeroWindowReturn))")
        #expect(drainError == nil, "the drain pass must complete the job: \(drainError ?? "")")

        // A new barrier call after the commit has landed.
        var postCommitError: String?
        do {
            try await engine.awaitIngestDrain(timeout: .zero)
        } catch {
            postCommitError = String(describing: error)
        }
        #expect(postCommitError == nil,
                "the barrier must succeed once the completion has committed: \(postCommitError ?? "")")
        #expect(try await peer.inFlight().isEmpty,
                "the independent connection must read no in-flight job after the post-commit barrier")
        let hits = try await engine.bm25TopK(query: "barrier commit fixture", limit: 5)
        #expect(hits.first?.id == record.id,
                "BM25 must return the canonical ID of the committed content")
        await engine.dropIngestQueue()
    }
}
