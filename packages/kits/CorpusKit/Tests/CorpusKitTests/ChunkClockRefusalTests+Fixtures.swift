// ChunkClockRefusalTests fixtures shared by the split files of the suite declared in ChunkClockRefusalTests.swift.
// Past 150 lines: the setup for ChunkClockRefusalTests's tests; one file keeps the helpers its tests share.

import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import QueueKit
import SubstrateTypes
import Testing
@testable import CorpusKit

extension ChunkClockRefusalTests {
    /// Writes a raw row at Int64.max with the chosen logical count (the true top by
    /// default). The packed `hlc` is an ordinary valid value; the full-width columns
    /// seed the clock. Direct storage writes put the clock at the boundary under test.
    static func seedTopRow(_ storage: any Storage, source: String, logical: Int32 = .max) async throws {
        try await storage.migrate(to: BundleStore.schemaDeclaration)
        _ = try await storage.rowStore.insert(table: "chunks", values: [
            "id": .uuid(UUID()),
            "source_id": .text(source),
            "start_offset": .int(0),
            "length": .int(3),
            "text": .text("top"),
            "hlc": .hlc(HLC(physicalTime: 1, logicalCount: 0, nodeID: 1)),
            "metadata": .json(Data("{}".utf8)),
            "created_at": .timestamp(Date(timeIntervalSince1970: 0)),
            "physical_time": .int(Int64.max),
            "logical_count": .int(Int64(logical)),
            "node_id": .int(1)
        ])
    }

    /// Counts hook calls by source across task boundaries.
    final class RefusalCallCounter: @unchecked Sendable {
        private let lock = NSLock()
        private var bySource: [String: Int] = [:]

        func next(_ sourceID: String = "") {
            lock.lock()
            bySource[sourceID, default: 0] += 1
            lock.unlock()
        }

        var count: Int { countsBySource.values.reduce(0, +) }

        var countsBySource: [String: Int] {
            lock.lock()
            defer { lock.unlock() }
            return bySource
        }
    }

    /// The number of stored chunks for a source.
    static func storedChunks(_ storage: any Storage, source: String) async throws -> Int {
        try await BundleStore(storage: storage).chunksForSource(source).count
    }

    /// The instant the refused ingests are given. Its physical time is far below
    /// Int64.max, so the refusal comes from the top row and not from the instant.
    static let refusalNow = Date(timeIntervalSinceReferenceDate: 1_000_000)

    /// Read each job's persisted terminal signal from the queue sibling, not just the
    /// completed-row count: a `.done` reply would retire a job but violate the refusal contract.
    func legacyTerminalStatuses(_ storage: any Storage, stream: StreamID) async throws -> [String] {
        let queueStorage = try SQLiteStorage(configuration: storage.configuration.queueSibling(filename: "queue.sqlite"))
        // A fresh instance: declare QueueKit's tables on it before reading `queuekit_jobs`.
        try await PersistenceKitBackend.openSchema(on: queueStorage)
        let rows = try await queueStorage.rowStore.query(
            table: "queuekit_jobs",
            where: .eq(Column(table: "queuekit_jobs", name: "stream_id"), .text(stream.rawValue)),
            orderBy: [], limit: nil, offset: nil
        )
        return rows.map { row in
            #expect(row["status"] == .text("done"), "each job must be terminal")
            guard case .text(let status)? = row["signal_status"] else {
                Issue.record("a terminal job must have a persisted signal status")
                return "missing"
            }
            return status
        }.sorted()
    }

    enum RefusedSourceRecoveryPath: String, CaseIterable, Equatable, Sendable {
        case single, batch, serialImport, shardedImport
    }

    /// A content engine over an in-memory estate, with one document put and a queue
    /// installed but no drain worker.
    struct RefusalContentFixture {
        let engine: CorpusContentEngine
        let queue: QueueKit
        /// The queue backend's storage, read directly for each job's persisted terminal signal.
        let queueStorage: InMemoryStorage
        let record: CorpusContentRecord
        let now = Date(timeIntervalSinceReferenceDate: 1_500_000)

        static func make(id: String = "drawer-refused") async throws -> RefusalContentFixture {
            let storage = InMemoryStorage(
                configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
            try await migrateStandaloneProfile(storage)
            let store = CorpusDocumentStore(storage: storage)
            let record = try await store.put(
                "refusal fixture text", id: id,
                now: Date(timeIntervalSinceReferenceDate: 1_500_000))
            let engine = try await CorpusContentEngine(
                storage: storage,
                configuration: try CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent),
                source: store)
            let queueStorage = InMemoryStorage(
                configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
            try await PersistenceKitBackend.openSchema(on: queueStorage)
            let queue = QueueKit(backend: PersistenceKitBackend(storage: queueStorage))
            await engine._refusalTestInstallQueue(queue)
            return RefusalContentFixture(engine: engine, queue: queue, queueStorage: queueStorage, record: record)
        }

        func enqueueUpsert(at offset: TimeInterval = 0) async throws {
            try await engine.enqueueChange(
                .upsert(id: record.id, revision: record.revision, digest: record.digest),
                cursor: nil, writeInstant: now.addingTimeInterval(offset))
        }

        func depth() async throws -> (pending: Int, inFlight: Int) {
            try await engine.ingestQueueDepth()
        }

        func completedCount() async throws -> Int {
            try await queue.completed(streamID: CorpusContentEngine.encodeStreamID).count
        }

        /// Each encode-stream job's persisted terminal signal, not just the completed-row count:
        /// a `.done` reply would also retire the job but violates the refusal contract.
        func terminalStatuses() async throws -> [String] {
            let stream = CorpusContentEngine.encodeStreamID
            let rows = try await queueStorage.rowStore.query(
                table: "queuekit_jobs",
                where: .eq(Column(table: "queuekit_jobs", name: "stream_id"), .text(stream.rawValue)),
                orderBy: [], limit: nil, offset: nil
            )
            return rows.map { row in
                #expect(row["status"] == .text("done"), "each job must be terminal")
                guard case .text(let status)? = row["signal_status"] else {
                    Issue.record("a terminal job must have a persisted signal status")
                    return "missing"
                }
                return status
            }.sorted()
        }

        func isIndexed() async throws -> Bool {
            try await engine.indexedContentIDs().contains(record.id)
        }
    }
}
