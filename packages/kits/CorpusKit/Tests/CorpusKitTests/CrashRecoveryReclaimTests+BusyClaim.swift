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
    // MARK: 2f. A busy claim invalidates earlier progress

    /// A busy-failed pass invalidates every progress tick made before it (CORPUSKIT_SPEC B-31).
    /// Within one scripted wait attempt, a real pass indexes the content and its terminal reply
    /// fails on a non-busy error. The job stays claimed, so the committed depth is unchanged. The
    /// next pass's claim then fails busy, which records the busy watermark over the indexing ticks.
    /// The zero window must therefore end at its first attempt, with drainTimeout.
    ///
    /// Both passes run inside the one poll, so the work and its invalidation occur inside the
    /// wait. Cleanup awaits a complete pass before the post-cleanup zero-window barrier;
    /// the negative assertion uses the initial zero-window barrier result.
    @Test("a busy claim invalidates progress made earlier in the same wait")
    func busyClaimInvalidatesEarlierProgress() async throws {
        let estate = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await migrateStandaloneProfile(estate)
        let source = CorpusDocumentStore(storage: estate)
        let now = Date(timeIntervalSinceReferenceDate: 1_500_000)
        let record = try await source.put("busy claim fixture text", id: "busy-claim", now: now)
        let engine = try await CorpusContentEngine(
            storage: estate,
            configuration: try CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent),
            source: source, models: [.deterministic])

        let queueStorage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await PersistenceKitBackend.openSchema(on: queueStorage)
        let realBackend = PersistenceKitBackend(storage: queueStorage)
        let flags = BarrierScriptFlags()
        let passFailures = Mutex<[String]>([])
        let indexedMidWait = Mutex<[CorpusContentID]>([])
        let depthSamples = Mutex<[Int]>([])
        let backend = BarrierScriptedBackend(inner: realBackend, flags: flags) { attempt, real in
            guard attempt == 1 else { return try await real.outstandingCount(stream: CorpusContentEngine.encodeStreamID) }
            // Real indexing, then a terminal reply that fails on a non-busy error.
            flags.failReply.withLock { $0 = true }
            do {
                _ = try await engine.drainContentPassOnce()
            } catch {
                passFailures.withLock { $0.append(String(describing: error)) }
            }
            flags.failReply.withLock { $0 = false }
            let indexed = try await engine.indexedContentIDs()
            indexedMidWait.withLock { $0 = indexed }
            // The next pass's claim fails busy.
            flags.failClaim.withLock { $0 = true }
            do {
                _ = try await engine.drainContentPassOnce()
            } catch {
                passFailures.withLock { $0.append(String(describing: error)) }
            }
            flags.failClaim.withLock { $0 = false }
            let depth = try await real.outstandingCount(stream: CorpusContentEngine.encodeStreamID)
            depthSamples.withLock { $0.append(depth) }
            return depth
        }
        let queue = QueueKit(backend: backend)
        try await engine._testInstallBarrierCommitQueue(queue)
        try await engine.enqueueChange(
            .upsert(id: record.id, revision: record.revision, digest: record.digest),
            cursor: nil, writeInstant: now)

        var barrierFailure: (any Error)?
        do {
            try await engine.awaitIngestDrain(timeout: .zero)
        } catch {
            barrierFailure = error
        }
        let attemptCount = await backend.attempts

        let timedOut: Bool
        if case .drainTimeout? = barrierFailure as? CorpusKitError {
            timedOut = true
        } else {
            timedOut = false
        }
        #expect(timedOut,
                "the zero-window barrier must end as CorpusKitError.drainTimeout; got \(String(describing: barrierFailure))")
        #expect(attemptCount == 1,
                "the busy claim must invalidate the indexing ticks, so the barrier must not re-arm; attempts: \(attemptCount)")
        let failures = passFailures.withLock { $0 }
        #expect(failures.count == 2
                && failures[0].contains("synthetic terminal reply failure")
                && failures[1].contains("database is locked"),
                "the first pass must fail on its reply and the second on its claim; failures: \(failures)")
        let indexed = indexedMidWait.withLock { $0 }
        #expect(indexed.contains(record.id), "the first pass must index the content before its reply fails")
        let samples = depthSamples.withLock { $0 }
        #expect(samples == [1], "the failed reply must leave the committed depth unchanged at one; samples: \(samples)")

        // Return the job that the failed reply left claimed, then drain it cleanly.
        _ = try await realBackend.reclaimInFlight(stream: CorpusContentEngine.encodeStreamID)
        _ = try await engine.drainContentPassOnce()
        var postCommitError: String?
        do {
            try await engine.awaitIngestDrain(timeout: .zero)
        } catch {
            postCommitError = String(describing: error)
        }
        #expect(postCommitError == nil,
                "the barrier must succeed once the claimed job has drained: \(postCommitError ?? "")")
        let depth = try await engine.ingestQueueDepth()
        #expect(depth.pending == 0 && depth.inFlight == 0,
                "the queue must read no outstanding job after the post-commit barrier")
        let hits = try await engine.bm25TopK(query: "busy claim fixture", limit: 5)
        #expect(hits.first?.id == record.id, "BM25 must return the canonical ID of the drained content")
        await engine.dropIngestQueue()
    }
}
