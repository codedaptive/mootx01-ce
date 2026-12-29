// Past 150 lines: one scenario test, terminal commits re-arming the drain barrier (2d).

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
    // MARK: 2d. Terminal commits re-arm the drain barrier

    /// Terminal commits that complete inside a barrier attempt re-arm the barrier (CORPUSKIT_SPEC
    /// B-31; S-267). Three jobs drain in one pass, each completed by its own terminal transaction.
    /// The barrier's mark is taken while the first terminal write is held, after the preparation
    /// ticks. Its zero window expires at its first poll unless the barrier re-arms.
    ///
    /// The scripted first poll releases the first commit and returns only after the second
    /// terminal write has run. The first commit therefore lands inside the first attempt,
    /// forcing a re-arm. The next poll waits for write 3, by which time commit 2 has landed.
    /// The independent peer's committed outstanding count must fall from three to one between
    /// those polls. The third commit stays held through the verdict, which must be drainTimeout,
    /// never success; the peer must still read one outstanding job when the barrier returns.
    ///
    /// The first two polls synchronize on terminal-write events. Their 30-second bounds fail
    /// stalled setup; the negative assertion uses the zero-window barrier result, not elapsed time.
    @Test("terminal commits re-arm the zero-window drain barrier")
    func terminalCommitsRearmDrainWindow() async throws {
        let dir = TestScratch.directory
            .appendingPathComponent("corpuskit-terminal-rearm-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }

        // Estate in memory. The queue is a real SQLite file, opened below.
        let estate = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await migrateStandaloneProfile(estate)
        let source = CorpusDocumentStore(storage: estate)
        let now = Date(timeIntervalSinceReferenceDate: 1_500_000)
        var changes: [(change: CorpusContentChange, cursor: String?, writeInstant: Date)] = []
        for index in 0..<3 {
            let record = try await source.put(
                "terminal rearm fixture \(index)", id: "rearm-\(index)", now: now)
            changes.append((.upsert(id: record.id, revision: record.revision, digest: record.digest), nil, now))
        }
        let engine = try await CorpusContentEngine(
            storage: estate,
            configuration: try CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent),
            source: source, models: [.deterministic])

        let queueConfiguration = EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: dir.appendingPathComponent("queue.sqlite"), busyTimeout: 5.0))
        let queueFile = try SQLiteStorage(configuration: queueConfiguration)
        try await PersistenceKitBackend.openSchema(on: queueFile)
        let peerFile = try SQLiteStorage(configuration: queueConfiguration)
        try await PersistenceKitBackend.openSchema(on: peerFile)
        let peer = PersistenceKitBackend(storage: peerFile)

        // Terminal writes 1 and 3 are held before COMMIT; write 2 commits freely.
        let gate = BarrierCommitGate(holdingTerminals: [1, 3])
        let backend = BarrierCommitPollingBackend(
            inner: PersistenceKitBackend(storage: BarrierCommitStorage(inner: queueFile, gate: gate)),
            peer: peer, gate: gate)
        try await engine._testInstallBarrierCommitQueue(QueueKit(backend: backend), committedOn: queueFile)
        try await engine.enqueueChangeBatch(changes)

        // The drain pass runs by hand. It parks inside the first terminal completion.
        let drain = Task { () -> String? in
            do {
                _ = try await engine.drainContentPassOnce()
                return nil
            } catch {
                return String(describing: error)
            }
        }
        var barrierFailure: (any Error)?
        var attemptCount = 0
        var committedDepth: [Int] = []
        var peerDepthAtVerdict: Int?
        var failure: (any Error)?
        do {
            // The mark follows preparation ticks; write 1 cannot commit until the first poll releases it.
            try await gate.awaitTerminalWritten(1)
            do {
                try await engine.awaitIngestDrain(timeout: .zero)
            } catch {
                barrierFailure = error
            }
            peerDepthAtVerdict = try await peer.outstandingCount(stream: CorpusContentEngine.encodeStreamID)
            attemptCount = await backend.attempts
            committedDepth = await backend.committedDepthAtAttempts
        } catch {
            failure = error
        }

        // Release every hold, then join the drain pass, even after a failed expectation.
        gate.release()
        let drainError = await drain.value
        if let failure {
            await engine.dropIngestQueue()
            throw failure
        }

        let timedOut: Bool
        if case .drainTimeout? = barrierFailure as? CorpusKitError {
            timedOut = true
        } else {
            timedOut = false
        }
        #expect(timedOut,
                "the zero-window barrier must end as CorpusKitError.drainTimeout while the final commit is held; got \(String(describing: barrierFailure))")
        #expect(attemptCount >= 2,
                "commits 1 and 2 land inside attempt 1, so the barrier must re-arm and attempt again; attempts: \(attemptCount)")
        #expect(committedDepth.first == 3,
                "premise: before any commit the peer reads all three jobs outstanding; peer depth per attempt: \(committedDepth)")
        #expect(committedDepth.count >= 2 && committedDepth[1] == 1,
                "commits 1 and 2 land inside attempt 1, so attempt 2 must read one outstanding job through the peer; peer depth per attempt: \(committedDepth)")
        #expect(peerDepthAtVerdict == 1,
                "the final terminal write must still be uncommitted when the barrier returns; peer outstanding at return: \(String(describing: peerDepthAtVerdict))")
        #expect(drainError == nil, "the drain pass must complete all jobs: \(drainError ?? "")")

        // A new barrier call after every commit has landed.
        var postCommitError: String?
        do {
            try await engine.awaitIngestDrain(timeout: .zero)
        } catch {
            postCommitError = String(describing: error)
        }
        #expect(postCommitError == nil,
                "the barrier must succeed once every terminal commit has landed: \(postCommitError ?? "")")
        let depth = try await engine.ingestQueueDepth()
        #expect(depth.pending == 0 && depth.inFlight == 0,
                "the queue must read no outstanding job after the post-commit barrier")
        let hits = try await engine.bm25TopK(query: "terminal rearm fixture", limit: 5)
        #expect(Set(hits.map { $0.id }) == Set(["rearm-0", "rearm-1", "rearm-2"]),
                "BM25 must return the canonical IDs of all committed content")
        await engine.dropIngestQueue()
    }
}
