import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import SubstrateTypes
import Testing
@testable import CorpusKit

/// A live external lease keeps mounted production workers from claiming the
/// submissions before the observer reads them through QueueKit's public drain.
private struct QueueClockFixture {
    let storage: SQLiteStorage
    let observer: QueueKit
    let leases: [DrainLease]

    static func make() async throws -> Self {
        let storage = try await runBlockingTestWork { try makeScratchStorage() }
        let sibling = try storage.configuration.queueSibling(filename: "queue.sqlite")
        let queueStorage = try await runBlockingTestWork { try SQLiteStorage(configuration: sibling) }
        try await PersistenceKitBackend.openSchema(on: queueStorage)
        let leases = ["encode", "import"].map {
            DrainLease(directory: TestScratch.directory, stream: $0, instanceToken: "queue-clock-observer-\($0)")
        }
        // Infrastructure lease time, not the deterministic submittedAt instant.
        // A future heartbeat keeps the bounded test independent of worker timing.
        for lease in leases { #expect(lease.tryAcquire(now: Date().addingTimeInterval(3600))) }
        return Self(storage: storage, observer: QueueKit(backend: PersistenceKitBackend(storage: queueStorage)), leases: leases)
    }

    func release() { for lease in leases { lease.release() } }

    func stamps(stream: String = "encode", count: Int, expectedIDs: [String]? = nil) async throws -> [HLC] {
        let jobs = try await observer.drain(stream: StreamID(rawValue: stream), limit: count + 1)
        #expect(jobs.count == count)
        if let expectedIDs {
            let ids = try jobs.map { entry in
                if let ingest = try? IngestJob.from(job: entry.job) { return ingest.sourceID }
                return try JSONDecoder().decode(ContentIndexJob.self, from: entry.job.payload).contentID
            }
            #expect(ids == expectedIDs)
        }
        for entry in jobs { try await observer.reply(to: entry.job.id, status: .done, artifacts: []) }
        return jobs.map { $0.job.submittedAt }
    }
}

@Suite("Queue clock", .serialized, .scratchDirectory)
struct QueueClockTests {
    private let now = Date(timeIntervalSince1970: 1000)

    @Test func mountedEnqueueSurvivesDropAndRemount() async throws {
        let fixture = try await QueueClockFixture.make()
        defer { fixture.release() }
        let corpus = try await Corpus(storage: fixture.storage)
        try await corpus.mountIngestQueue()
        try await corpus.enqueueIngest("First queued document.", sourceID: "first", now: now)
        await corpus.dropIngestQueue()
        try await corpus.mountIngestQueue()
        try await corpus.enqueueIngest("Second queued document.", sourceID: "second", now: now)
        let stamps = try await fixture.stamps(count: 2)
        #expect(stamps.map(\.physicalTime) == [1_000_000, 1_000_000])
        #expect(stamps.map(\.logicalCount) == [0, 1])
        await corpus.dropIngestQueue()
    }

    @Test func corpusAndEngineShareMountedEncodeSequence() async throws {
        let fixture = try await QueueClockFixture.make()
        defer { fixture.release() }
        let corpus = try await Corpus(storage: fixture.storage)
        let engine = try await CorpusContentEngine(standaloneOn: fixture.storage)
        try await corpus.mountIngestQueue()
        try await engine.mountIngestQueue()
        try await corpus.enqueueIngest("Corpus submission.", sourceID: "corpus", now: now)
        try await engine.enqueueChange(.remove(id: "engine", revision: 1), cursor: nil, writeInstant: now)
        let stamps = try await fixture.stamps(count: 2)
        #expect(stamps.map(\.logicalCount) == [0, 1])
        #expect(Set(stamps.map(\.packed)).count == 2)
        await corpus.dropIngestQueue()
        await engine.dropIngestQueue()
    }

    @Test func concurrentShippedEnqueuesAreDistinct() async throws {
        let fixture = try await QueueClockFixture.make()
        defer { fixture.release() }
        let corpus = try await Corpus(storage: fixture.storage)
        let engine = try await CorpusContentEngine(standaloneOn: fixture.storage)
        try await corpus.mountIngestQueue()
        try await engine.mountIngestQueue()
        try await withThrowingTaskGroup(of: Void.self) { group in
            for index in 0..<12 {
                group.addTask {
                    if index.isMultiple(of: 2) {
                        try await corpus.enqueueIngest("Concurrent queued document \(index).", sourceID: "c-\(index)", now: now)
                    } else {
                        try await engine.enqueueChange(.remove(id: "e-\(index)", revision: 1), cursor: nil, writeInstant: now)
                    }
                }
            }
            try await group.waitForAll()
        }
        let stamps = try await fixture.stamps(count: 12)
        #expect(stamps.map(\.logicalCount) == Array(Int32(0)..<12))
        #expect(Set(stamps.map(\.packed)).count == 12)
        await corpus.dropIngestQueue()
        await engine.dropIngestQueue()
    }

    @Test func shippedBatchVerbsOrderStampsWithinAndAcrossCalls() async throws {
        let fixture = try await QueueClockFixture.make()
        defer { fixture.release() }
        let corpus = try await Corpus(storage: fixture.storage)
        let engine = try await CorpusContentEngine(standaloneOn: fixture.storage)
        try await corpus.mountIngestQueue()
        try await engine.mountIngestQueue()
        for round in 0..<2 {
            let base = Int32(round * 6)
            let items = (0..<2).map { (text: "Batch document \(round)-\($0).", sourceID: "batch-\(round)-\($0)", now: now) }
            try await corpus.enqueueIngestBatch(items)
            #expect(try await fixture.stamps(count: 2, expectedIDs: items.map(\.sourceID)).map(\.logicalCount) == [base, base + 1])
            try await corpus.enqueueIngestBatchImport(items)
            #expect(try await fixture.stamps(stream: "import", count: 2, expectedIDs: items.map(\.sourceID)).map(\.logicalCount) == [base + 2, base + 3])
            try await engine.enqueueChangeBatch((0..<2).map {
                (change: .remove(id: "engine-\(round)-\($0)", revision: 1), cursor: nil, writeInstant: now)
            })
            #expect(try await fixture.stamps(count: 2, expectedIDs: (0..<2).map { "engine-\(round)-\($0)" }).map(\.logicalCount) == [base + 4, base + 5])
        }
        await corpus.dropIngestQueue()
        await engine.dropIngestQueue()
    }

    @Test func plainQueueSendDoesNotCarryAtPackedLogicalBoundary() throws {
        // Clock-only: 65,538 persisted queue rows are unnecessary to prove that
        // submittedAt retains its full logical field rather than packed carry.
        let clock = EstateHLCClock()
        var last = HLC(physicalTime: 0, logicalCount: 0, nodeID: 1)
        for _ in 0..<65_538 { last = try clock.queueStamp(now: now) }
        #expect(last.physicalTime == 1_000_000)
        #expect(last.logicalCount == 65_537)
        let negative = try EstateHLCClock().queueStamp(now: Date(timeIntervalSince1970: -1))
        // Plain send retains the generator's initial physical zero for a
        // regressing input; this is generator ordering, not an input clamp.
        #expect(negative.physicalTime == 0)
        #expect(negative.logicalCount == 1)
    }

    @Test func queueStampRefusesAtTheTopAndKeepsTheQueueClock() {
        let clock = EstateHLCClock(queue: HLCGenerator(nodeID: 1, lastPhysical: Int64.max, lastLogical: Int32.max))
        #expect(throws: CorpusKitError.counterExhausted) {
            try clock.queueStamp(now: Date(timeIntervalSince1970: 1000))
        }
        #expect(throws: CorpusKitError.counterExhausted) {
            try clock.queueStamp(now: Date(timeIntervalSince1970: 1000))
        }
    }
}
