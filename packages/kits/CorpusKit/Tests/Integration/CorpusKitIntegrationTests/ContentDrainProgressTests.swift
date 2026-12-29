import Foundation
import Testing
import PersistenceKit
import PersistenceKitInMemory
import SynapseKit
import EngramLib
import QueueKit
import CorpusKitTestSupport
@testable import CorpusKit

/// Each nonempty inference waits for one permit released by the test.
private actor DrainInferenceGate {
    private var permits = 0
    private var waiters: [CheckedContinuation<Void, Never>] = []
    func acquire() async {
        if permits > 0 { permits -= 1; return }
        await withCheckedContinuation { waiters.append($0) }
    }
    func release(_ count: Int) {
        for _ in 0..<count {
            if waiters.isEmpty { permits += 1 }
            else { waiters.removeFirst().resume() }
        }
    }
}

/// Stateless so fixture setup never trains or encodes before the claimed jobs.
private final class DrainProgressProvider: EmbeddingProvider, @unchecked Sendable {
    let modelID = "content-drain-progress"
    let modelVersion = "1.0.0"
    private let lock = NSLock()
    private var starts = 0
    private let gate = DrainInferenceGate()
    let startSignal = AsyncStream<Void>.makeStream(bufferingPolicy: .bufferingNewest(1))

    private func noteStart() {
        lock.lock(); starts += 1; lock.unlock()
        startSignal.continuation.yield(())
    }
    var started: Int { lock.lock(); defer { lock.unlock() }; return starts }
    func releaseJobs(_ count: Int = 1) async { await gate.release(count) }

    func embed(_ text: String) async throws -> Engram {
        guard !text.isEmpty else { return .zero }
        noteStart()
        await gate.acquire()
        return .zero
    }

    // Explicitly one permit per job even when both vector lanes are requested.
    func embedPair(_ text: String) async throws -> (engram: Engram, floats: [Float]) {
        (try await embed(text), [])
    }
}

private actor DrainProgressSource: CorpusContentSource {
    let records: [String: CorpusContentRecord]
    init(ids: [String]) {
        records = Dictionary(uniqueKeysWithValues: ids.map { id in
            let text = "drain"
            return (id, CorpusContentRecord(id: id, revision: 1,
                digest: CorpusContentDigest.digest(text), text: text,
                filedAt: Date(timeIntervalSince1970: 1_000)))
        })
    }
    func record(for id: CorpusContentID) async throws -> CorpusContentRecord? { records[id] }
    func activeContentIDs() async throws -> [CorpusContentID] { records.keys.sorted() }
    func changes(since cursor: String?, limit: Int) async throws -> CorpusContentChangeBatch { .empty }
}

/// Each nonempty poll completes one real pass, then returns its pre-pass count.
private actor DrainProgressBackend: QueueBackend {
    private let inner: any QueueBackend
    private let engine: CorpusContentEngine
    private(set) var polls = 0
    private(set) var completedPasses = 0

    init(inner: any QueueBackend, engine: CorpusContentEngine) {
        self.inner = inner
        self.engine = engine
    }

    func write(_ job: Job) async throws { try await inner.write(job) }
    func writeBatch(_ jobs: [Job]) async throws -> Int { try await inner.writeBatch(jobs) }
    func drainAvailable(limit: Int) async throws -> [(job: Job, sessionID: SessionID)] {
        try await inner.drainAvailable(limit: min(limit, 4))
    }
    func drainAvailable(stream: StreamID, limit: Int) async throws -> [(job: Job, sessionID: SessionID)] {
        try await inner.drainAvailable(stream: stream, limit: min(limit, 4))
    }
    func pendingCount() async throws -> Int { try await inner.pendingCount() }
    func pendingCount(stream: StreamID) async throws -> Int { try await inner.pendingCount(stream: stream) }
    func watch(handler: @escaping @Sendable (Job, SessionID) async throws -> Void) async throws {
        try await inner.watch(handler: handler)
    }
    func complete(_ jobID: JobID, status: ObservationStatus, artifacts: [ArtifactRef]) async throws {
        try await inner.complete(jobID, status: status, artifacts: artifacts)
    }
    func completeBatch(_ completions: [(jobID: JobID, status: ObservationStatus)]) async throws -> Int {
        try await inner.completeBatch(completions)
    }
    func inFlight() async throws -> [Job] { try await inner.inFlight() }
    func inFlightCount() async throws -> Int { try await inner.inFlightCount() }
    func inFlightCount(stream: StreamID) async throws -> Int { try await inner.inFlightCount(stream: stream) }
    func completed(streamID: StreamID?) async throws -> [Job] { try await inner.completed(streamID: streamID) }
    func outstandingCount() async throws -> Int { try await inner.outstandingCount() }
    func outstandingCount(stream: StreamID) async throws -> Int {
        let outstanding = try await inner.outstandingCount(stream: stream)
        polls += 1
        if outstanding > 0 {
            let pass = try await engine.drainContentPassOnce()
            if pass.claimed > pass.deferredBusy { completedPasses += 1 }
        }
        return outstanding
    }
}

extension CorpusContentEngine {
    /// Install the scripted queue without starting an independent drain worker.
    fileprivate func _testInstallProgressQueue(_ queue: QueueKit) {
        ingestQueue = queue
    }
}

@Suite("ContentDrainProgress", .serialized, .scratchDirectory)
struct ContentDrainProgressTests {
    private func fixture(count: Int) async throws
        -> (any Storage, CorpusContentEngine, DrainProgressProvider, [String], AsyncStream<TableChange>) {
        let storage = try await runBlockingTestWork { try makeScratchStorage() }
        let ids = (0..<count).map { "progress-\($0)" }
        let source = DrainProgressSource(ids: ids)
        let provider = DrainProgressProvider()
        let configuration = try CorpusContentConfiguration(mode: .attached, indexUnit: .wholeContent)
        let engine = try await CorpusContentEngine(storage: storage,
            configuration: configuration, source: source,
            models: [.randomIndexing(provider: provider)])
        try await engine.mountIngestQueue()
        let queue = try #require(await engine.ingestQueue)
        let completions = try queueTerminalEvents(queue)
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        var changes: [(change: CorpusContentChange, cursor: String?, writeInstant: Date)] = []
        for id in ids {
            let record = try #require(await source.record(for: id))
            changes.append((.upsert(id: id, revision: record.revision, digest: record.digest), nil, now))
        }
        // A single enqueue makes the entire workload available to one claim.
        try await engine.enqueueChangeBatch(changes)
        await withTaskGroup(of: Void.self) { group in
            group.addTask {
                for await _ in provider.startSignal.stream { return }
            }
            group.addTask { try? await Task.sleep(for: .seconds(10)) }
            _ = await group.next()
            group.cancelAll()
        }
        #expect(provider.started > 0, "wait starts only after a job is claimed and embedding")
        return (storage, engine, provider, ids, completions)
    }

    private func finishFixture(
        storage: any Storage, engine: CorpusContentEngine, completions: AsyncStream<TableChange>, count: Int
    ) async throws -> [CorpusContentID] {
        do {
            try await awaitTerminalJobs(completions, count: count, stream: CorpusContentEngine.encodeStreamID)
            try await engine.publishVectorIndex()
            let indexed = try await engine.indexedContentIDs()
            await engine.dropIngestQueue()
            await storage.close()
            return indexed
        } catch {
            await engine.dropIngestQueue()
            await storage.close()
            throw error
        }
    }

    @Test("a drain re-arms expired windows while real passes complete")
    func progressingBatchSettles() async throws {
        let storage = try await runBlockingTestWork { try makeScratchStorage() }
        let ids = (0..<12).map { "progress-\($0)" }
        let source = DrainProgressSource(ids: ids)
        let configuration = try CorpusContentConfiguration(mode: .attached, indexUnit: .wholeContent)
        let engine = try await CorpusContentEngine(storage: storage,
            configuration: configuration, source: source, models: [.deterministic])
        do {
            // The queue has its own store, as in ContentDrainLateBusyTests, so its
            // tables stay out of the estate database.
            let queueStorage = InMemoryStorage(
                configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
            try await PersistenceKitBackend.openSchema(on: queueStorage)
            let backend = DrainProgressBackend(
                inner: PersistenceKitBackend(storage: queueStorage), engine: engine)
            await engine._testInstallProgressQueue(QueueKit(backend: backend))
            let now = Date(timeIntervalSince1970: 1_700_000_000)
            var changes: [(change: CorpusContentChange, cursor: String?, writeInstant: Date)] = []
            for id in ids {
                let record = try #require(await source.record(for: id))
                changes.append((.upsert(id: id, revision: record.revision, digest: record.digest), nil, now))
            }
            try await engine.enqueueChangeBatch(changes)

            // A zero window makes every pre-pass nonzero count time out in one
            // poll. The real pass ticks between the waiter's mark and its check.
            try await engine.awaitIngestDrain(timeout: .zero)

            #expect(Set(try await engine.indexedContentIDs()) == Set(ids))
            let depth = try await engine.ingestQueueDepth()
            #expect(depth.pending == 0 && depth.inFlight == 0)
            let polls = await backend.polls
            let completedPasses = await backend.completedPasses
            let rearmCount = polls - 1
            #expect(rearmCount == completedPasses)
            #expect(rearmCount >= 2)
            #expect(completedPasses == 3, "twelve jobs require three four-job passes")
            await engine.dropIngestQueue()
            await storage.close()
        } catch {
            await engine.dropIngestQueue()
            await storage.close()
            throw error
        }
    }

    @Test("a drain with no progress inside the window throws drainTimeout")
    func stalledJobTimesOut() async throws {
        let (storage, engine, provider, ids, completions) = try await fixture(count: 1)
        // A broken timeout must still return once this independent release fires.
        let safetyRelease = Task {
            do { try await Task.sleep(for: .seconds(3)) }
            catch { return }
            await provider.releaseJobs(ids.count)
        }
        var failure: (any Error)?
        do { try await engine.awaitIngestDrain(timeout: .milliseconds(300)) }
        catch { failure = error }
        safetyRelease.cancel()
        await provider.releaseJobs(ids.count)
        await safetyRelease.value
        let indexed = try await finishFixture(
            storage: storage, engine: engine, completions: completions, count: ids.count)
        #expect((failure as? CorpusKitError) == .drainTimeout(pending: 0, inFlight: 1))
        #expect(Set(indexed) == Set(ids))
    }

    @Test("drainAwait maps QueueKit timeout depths")
    func mapsTimeoutDepths() {
        let mapped = CorpusKitError.drainAwait(QueueError.drainTimeout(pending: 3, inFlight: 4))
        #expect((mapped as? CorpusKitError) == .drainTimeout(pending: 3, inFlight: 4))
    }

    @Test("drainAwait returns a non-timeout error unchanged")
    func preservesOtherError() {
        final class Sentinel: Error {}
        let original = Sentinel()
        let mapped = CorpusKitError.drainAwait(original)
        #expect((mapped as? Sentinel) === original)
    }
}
