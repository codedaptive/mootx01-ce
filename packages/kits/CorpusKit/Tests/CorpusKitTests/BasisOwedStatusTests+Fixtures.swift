// BasisOwedStatusTests fixtures shared by the split files of the suite declared in BasisOwedStatusTests.swift.
// Past 150 lines: the setup for BasisOwedStatusTests's tests; one file keeps the helpers its tests share.

import Testing
import Foundation
import PersistenceKit
import CorpusKitProviders
@testable import CorpusKit
import CorpusKitTestSupport

extension BasisOwedStatusTests {
    func makeCounted() async throws -> (any Storage, ReadCounters) {
        let counters = ReadCounters()
        return (CountingStorage(inner: try await runBlockingTestWork { try makeScratchStorage() }, counters: counters), counters)
    }

    /// A standalone engine over `source`; Random Indexing (trainable) unless
    /// the test needs only index-state rows.
    func makeEngine(
        _ storage: any Storage, _ source: MapSource,
        models: [EmbeddingModel] = [.randomIndexing(provider: RandomIndexingProvider())]
    ) async throws -> CorpusContentEngine {
        let config = try CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent)
        return try await CorpusContentEngine(
            storage: storage, configuration: config, source: source, models: models)
    }

    func seed(_ source: MapSource, _ count: Int) async {
        for i in 0..<count {
            await source.put(id: String(format: "owed-%03d", i), text: "owed corpus row \(i) alpha beta")
        }
    }

    // MARK: - Counting storage
    final class ReadCounters: @unchecked Sendable {
        private let lock = NSLock()
        private var basisReadCount = 0
        private var basisMetaReadCount = 0
        private var basisPayloadRowCount = 0
        private var indexStateRowCount = 0
        func reset() {
            lock.lock(); defer { lock.unlock() }
            basisReadCount = 0
            basisMetaReadCount = 0
            basisPayloadRowCount = 0
            indexStateRowCount = 0
        }
        var basisReads: Int { lock.lock(); defer { lock.unlock() }; return basisReadCount }
        var basisMetaReads: Int { lock.lock(); defer { lock.unlock() }; return basisMetaReadCount }
        var basisPayloadRows: Int { lock.lock(); defer { lock.unlock() }; return basisPayloadRowCount }
        var indexStateRows: Int { lock.lock(); defer { lock.unlock() }; return indexStateRowCount }
        func observe(table: String, rows: [StorageRow]) {
            lock.lock(); defer { lock.unlock() }
            switch table {
            case "corpus_provider_basis_meta": basisMetaReadCount += 1
            case "corpus_provider_basis":
                basisReadCount += 1
                basisPayloadRowCount += rows.filter { $0["basis"] != nil }.count
            case "corpus_index_state": indexStateRowCount += rows.count
            default: break
            }
        }
    }

    struct CountingRowStore: RowStore {
        let inner: any RowStore
        let counters: ReadCounters

        func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
            try await inner.insert(table: table, values: values)
        }
        func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
            try await inner.upsert(table: table, values: values, conflictColumns: conflictColumns)
        }
        func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
            try await inner.update(table: table, values: values, where: predicate)
        }
        func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
            try await inner.delete(table: table, where: predicate)
        }
        func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                   limit: Int?, offset: Int?) async throws -> [StorageRow] {
            let rows = try await inner.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
            counters.observe(table: table, rows: rows)
            return rows
        }
        // Forwarded to the backend's own override so the column projection is
        // pushed into SQL exactly as in production.
        func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                   limit: Int?, offset: Int?, columns: [String]?) async throws -> [StorageRow] {
            let rows = try await inner.query(table: table, where: predicate, orderBy: orderBy,
                                             limit: limit, offset: offset, columns: columns)
            counters.observe(table: table, rows: rows)
            return rows
        }
        func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
            let count = try await inner.count(table: table, where: predicate)
            counters.observe(table: table, rows: [])
            return count
        }
        func querySkipCorrupt(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                              limit: Int?, offset: Int?, columns: [String]?) async throws -> (rows: [StorageRow], skipped: Int) {
            try await inner.querySkipCorrupt(table: table, where: predicate, orderBy: orderBy,
                                             limit: limit, offset: offset, columns: columns)
        }
    }

    /// A class, not a struct: `CorpusVectorStoreLookup` refuses a non-class storage, and the
    /// shared VectorStore is keyed on this wrapper's instance.
    final class CountingStorage: Storage {
        let inner: any Storage
        let counters: ReadCounters

        init(inner: any Storage, counters: ReadCounters) {
            self.inner = inner
            self.counters = counters
        }

        var configuration: EstateConfiguration { inner.configuration }
        var rowStore: any RowStore { CountingRowStore(inner: inner.rowStore, counters: counters) }
        var blobStore: any BlobStore { inner.blobStore }
        var auditLog: any AuditLog { inner.auditLog }
        var observer: any StorageObserver { inner.observer }
        func open(schema: SchemaDeclaration) async throws { try await inner.open(schema: schema) }
        func close() async { await inner.close() }
        func transaction<T: Sendable>(
            isolation: IsolationLevel,
            _ block: @Sendable (any StorageTransaction) async throws -> T
        ) async throws -> T {
            try await inner.transaction(isolation: isolation) { [counters] txn in
                try await block(CountingTransaction(inner: txn, counters: counters))
            }
        }
        func currentSchemaVersion() async throws -> Int { try await inner.currentSchemaVersion() }
        func currentSchemaVersion(for kitID: String) async throws -> Int {
            try await inner.currentSchemaVersion(for: kitID)
        }
        func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
            try await inner.renameSchemaKit(from: oldKitID, to: newKitID)
        }
        func openExisting(schema: SchemaDeclaration) async throws { try await inner.openExisting(schema: schema) }
        func migrate(to schema: SchemaDeclaration) async throws { try await inner.migrate(to: schema) }
    }

    actor MapSource: CorpusContentSource {
        private var records: [String: CorpusContentRecord] = [:]
        func put(id: String, text: String) {
            records[id] = CorpusContentRecord(
                id: id, revision: 1, digest: CorpusContentDigest.digest(text), text: text,
                filedAt: Date(timeIntervalSince1970: 1_000))
        }
        func record(for id: CorpusContentID) async throws -> CorpusContentRecord? { records[id] }
        func activeContentIDs() async throws -> [CorpusContentID] { records.keys.sorted() }
        func changes(since cursor: String?, limit: Int) async throws -> CorpusContentChangeBatch { .empty }
    }

    /// Mirrors `CorpusContentEngine.basisRetrainGrowthFloor` — documents the corpus
    /// must grow by before a retrain is owed (the larger of this and 10%).
    static let growthFloor = 25

    static let riModelID = RandomIndexingProvider().modelID

    /// The owed decision, computed from a full basis load and a
    /// full state read, for a slot that has a non-empty digest.
    func referenceOwed(_ storage: any Storage) async throws -> Bool {
        let version = RandomIndexingProvider().modelVersion
        guard let basis = try await BasisStore(storage: storage).load(modelID: Self.riModelID, modelVersion: version)
        else { return true }
        let count = try await CorpusIndexStateStore(storage: storage).activeIndexedStates().count
        let trained = basis.trainedChunkCount
        let gate = max(Self.growthFloor, Int((Double(trained) * 0.10).rounded(.up)))
        return count - trained >= gate
    }
}
