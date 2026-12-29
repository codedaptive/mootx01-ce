import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import Synchronization
import Testing
@testable import CorpusKit

@Suite("Content drain: late busy writes", .serialized)
struct ContentDrainLateBusyTests {
    @Test("late-busy passes invalidate progress until a clear pass completes", arguments: ["iix_termfreqs", "corpus_index_state"])
    func lateBusyPassInvalidatesProgressUntilAClearPassCompletes(table: String) async throws {
        let base = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let control = LateBusyControl()
        let storage = LateBusyStorage(inner: base, control: control)
        try await migrateStandaloneProfile(storage)
        let source = CorpusDocumentStore(storage: storage)
        let now = Date(timeIntervalSinceReferenceDate: 1_500_000)
        let record = try await source.put("busy store fixture", id: table, now: now)
        let engine = try await CorpusContentEngine(
            storage: storage,
            configuration: try CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent),
            source: source, models: [.deterministic])
        let queueStorage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await PersistenceKitBackend.openSchema(on: queueStorage)
        let queue = QueueKit(backend: PersistenceKitBackend(storage: queueStorage))
        await engine._testInstallLateBusyQueue(queue)
        control.target.withLock { $0 = table }
        try await engine.enqueueChange(
            .upsert(id: record.id, revision: record.revision, digest: record.digest),
            cursor: nil, writeInstant: now)

        for _ in 0..<3 {
            let mark = engine.ingestDrainProgress.withLock { $0.completed }
            #expect(!engine.hasIngestDrainProgress(since: mark))
            do {
                _ = try await engine.drainContentPassOnce()
                Issue.record("\(table): the late-busy pass must throw a store-busy error")
            } catch {
                #expect(CorpusContentEngine.isStoreBusy(error))
            }
            let progress = engine.ingestDrainProgress.withLock { $0 }
            #expect(progress.completed > mark, "preparation finished before the late-busy write")
            #expect(progress.busyFailure == progress.completed)
            #expect(!engine.hasIngestDrainProgress(since: mark),
                    "\(table): ticks invalidated by a late-busy pass must not re-arm the waiter")
            let depth = try await engine.ingestQueueDepth()
            #expect(depth.pending == 1 && depth.inFlight == 0)
            #expect(try await queue.completed(streamID: CorpusContentEngine.encodeStreamID).count == 0)
            #expect(try await !engine.indexedContentIDs().contains(record.id), "no checkpoint committed")
        }
        #expect(control.failures.withLock { $0 } == 3)

        control.target.withLock { $0 = nil }
        let mark = engine.ingestDrainProgress.withLock { $0.completed }
        let pass = try await engine.drainContentPassOnce()
        #expect(pass.claimed == 1 && pass.deferredBusy == 0)
        #expect(engine.hasIngestDrainProgress(since: mark), "clear-pass ticks follow the busy failure")
        let settled = engine.ingestDrainProgress.withLock { $0.completed }
        #expect(!engine.hasIngestDrainProgress(since: settled), "an unchanged attempt mark cannot re-arm")
        let depth = try await engine.ingestQueueDepth()
        #expect(depth.pending == 0 && depth.inFlight == 0)
        #expect(try await queue.completed(streamID: CorpusContentEngine.encodeStreamID).count == 1)
        #expect(try await engine.indexedContentIDs().contains(record.id))
        let hits = try await engine.bm25TopK(query: "busy store fixture", limit: 5)
        #expect(hits.contains { $0.id == record.id }, "the job is searchable once the store clears")
    }

    @Test("late-busy writes do not re-arm the live barrier", arguments: ["iix_termfreqs", "corpus_index_state"])
    func lateBusyTimesOutTheLiveBarrier(table: String) async throws {
        let base = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let control = LateBusyControl()
        let storage = LateBusyStorage(inner: base, control: control)
        try await migrateStandaloneProfile(storage)
        let source = CorpusDocumentStore(storage: storage)
        let now = Date(timeIntervalSinceReferenceDate: 1_500_000)
        let record = try await source.put("busy store fixture text", id: table, now: now)
        let engine = try await CorpusContentEngine(
            storage: storage,
            configuration: try CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent),
            source: source, models: [.deterministic])
        control.target.withLock { $0 = table }
        try await engine.enqueueChange(
            .upsert(id: record.id, revision: record.revision, digest: record.digest),
            cursor: nil, writeInstant: now)
        let clock = ContinuousClock()
        await withTaskGroup(of: Void.self) { group in
            group.addTask {
                for await _ in control.changes.stream { return }
            }
            group.addTask { try? await Task.sleep(for: .seconds(10)) }
            _ = await group.next()
            group.cancelAll()
        }
        let reachedLateWrite = control.failures.withLock { $0 } > 0
        let failuresBefore = control.failures.withLock { $0 }
        let started = clock.now
        let outcome = await withTaskGroup(of: LateBusyWaitOutcome.self) { group in
            group.addTask {
                do {
                    try await engine.awaitIngestDrain(timeout: .seconds(1))
                    return .drained
                } catch {
                    if case .drainTimeout? = error as? CorpusKitError { return .timedOut }
                    return .failed(String(describing: error))
                }
            }
            group.addTask {
                try? await Task.sleep(for: .seconds(10))
                return .stillWaiting
            }
            let first = await group.next() ?? .stillWaiting
            group.cancelAll()
            return first
        }
        let elapsed = started.duration(to: clock.now)
        let failuresDuring = control.failures.withLock { $0 } - failuresBefore
        let depth = try await engine.ingestQueueDepth()
        let checkpointed = try await engine.indexedContentIDs().contains(record.id)
        await engine.dropIngestQueue()
        #expect(reachedLateWrite, "the worker reached the selected late write")
        #expect(failuresDuring > 0, "late-busy retries continued during the wait")
        #expect(depth.pending + depth.inFlight == 1, "the same job remains outstanding")
        #expect(!checkpointed, "no checkpoint committed")
        #expect(outcome == .timedOut && elapsed < .seconds(10),
                "\(table): the 1 s barrier kept re-arming past 10 s on late-busy progress; outcome \(outcome), elapsed \(elapsed), late-busy failures during the wait \(failuresDuring)")
    }
}
