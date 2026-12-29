// The depth probe counts, it never lists.
//
// `ingestQueueDepth()` is polled in a loop by the reindex backfill's
// backpressure wait. Listing every in-flight job row costs O(in-flight rows) per
// poll, which stalls a million-drawer import, so the probe must answer from the
// backend's aggregate counts alone. The spy backend counts
// every call that would list or decode job rows; the probe must make none.

import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import SubstrateTypes
import Testing
@testable import CorpusKit

/// A QueueBackend that forwards to a real PersistenceKitBackend and counts the
/// calls that list job rows (`inFlight`, `completed`).
private final class RowListingSpyBackend: QueueBackend, @unchecked Sendable {
    private let inner: PersistenceKitBackend
    private let lock = NSLock()
    private var listCalls = 0

    init(_ inner: PersistenceKitBackend) { self.inner = inner }

    /// How many row-listing calls have been made so far.
    var rowListingCalls: Int { lock.lock(); defer { lock.unlock() }; return listCalls }

    private func noteListing() { lock.lock(); listCalls += 1; lock.unlock() }

    func write(_ job: Job) async throws { try await inner.write(job) }
    func writeBatch(_ jobs: [Job]) async throws -> Int { try await inner.writeBatch(jobs) }
    func drainAvailable(limit: Int) async throws -> [(job: Job, sessionID: SessionID)] {
        try await inner.drainAvailable(limit: limit)
    }
    func drainAvailable(stream: StreamID, limit: Int) async throws -> [(job: Job, sessionID: SessionID)] {
        try await inner.drainAvailable(stream: stream, limit: limit)
    }
    func pendingCount() async throws -> Int { try await inner.pendingCount() }
    func pendingCount(stream: StreamID) async throws -> Int {
        try await inner.pendingCount(stream: stream)
    }
    func watch(
        handler: @escaping @Sendable (Job, SessionID) async throws -> Void
    ) async throws { try await inner.watch(handler: handler) }
    func complete(
        _ jobID: JobID, status: ObservationStatus, artifacts: [ArtifactRef]
    ) async throws { try await inner.complete(jobID, status: status, artifacts: artifacts) }
    func completeBatch(
        _ completions: [(jobID: JobID, status: ObservationStatus)]
    ) async throws -> Int { try await inner.completeBatch(completions) }
    func inFlight() async throws -> [Job] {
        noteListing()
        return try await inner.inFlight()
    }
    func completed(streamID: StreamID?) async throws -> [Job] {
        noteListing()
        return try await inner.completed(streamID: streamID)
    }
    func inFlightCount() async throws -> Int { try await inner.inFlightCount() }
    func inFlightCount(stream: StreamID) async throws -> Int {
        try await inner.inFlightCount(stream: stream)
    }
}

private func makeJob(_ seq: Int, stream: StreamID) -> Job {
    Job(
        id: JobID(rawValue: String(format: "depth-%04d", seq)),
        streamID: stream,
        submittedAt: HLC(
            physicalTime: 1_700_000_000_000 + Int64(seq), logicalCount: 0, nodeID: 1),
        priority: 50,
        payload: Data("p\(seq)".utf8),
        extensions: [:])
}

@Suite("ingestQueueDepth reads no job rows", .serialized)
struct IngestQueueDepthReadsNoRowsTests {

    @Test("pending and in-flight come from counts; no row listing happens")
    func depthUsesCountsOnly() async throws {
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await migrateStandaloneProfile(storage)
        let engine = try await CorpusContentEngine(
            storage: storage,
            configuration: try CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent),
            source: CorpusDocumentStore(storage: storage))

        let queueStorage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await PersistenceKitBackend.openSchema(on: queueStorage)
        let real = PersistenceKitBackend(storage: queueStorage)
        let spy = RowListingSpyBackend(real)
        await engine._testInstallQueue(QueueKit(backend: spy))

        // Encode: 3 claimed, 2 pending. Import: 2 claimed (must not inflate the
        // encode probe).
        let encode = CorpusContentEngine.encodeStreamID
        let importStream = StreamID(rawValue: "import")
        var seq = 0
        func next() -> Int { seq += 1; return seq }
        for _ in 0..<3 { try await real.write(makeJob(next(), stream: encode)) }
        for _ in 0..<2 { try await real.write(makeJob(next(), stream: importStream)) }
        _ = try await real.drainAvailable(limit: 100_000)
        for _ in 0..<2 { try await real.write(makeJob(next(), stream: encode)) }

        let depth = try await engine.ingestQueueDepth()
        #expect(depth.pending == 2)
        #expect(depth.inFlight == 3)
        #expect(spy.rowListingCalls == 0, "the depth probe must not list job rows")
    }
}

extension CorpusContentEngine {
    /// Install a queue without mounting the drain worker.
    fileprivate func _testInstallQueue(_ queue: QueueKit) {
        ingestQueue = queue
    }
}
