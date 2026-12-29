// BulkReembedTests fixtures shared by the split files of the suite declared in BulkReembedTests.swift.
// Past 150 lines: the setup for BulkReembedTests's tests; one file keeps the helpers its tests share.

import Testing
import Foundation
import PersistenceKit
@testable import PersistenceKitSQLite
import CorpusKitProviders
@testable import CorpusKit
import CorpusKitTestSupport

extension BulkReembedTests {
    actor BulkSource: CorpusContentSource {
        private var records: [String: CorpusContentRecord] = [:]
        /// `records(for:)` calls still allowed before it throws; nil = never throws.
        private var batchReadsLeft: Int?
        /// Batched reads served so far (training and re-embed both read through it).
        private(set) var batchReads = 0

        func put(id: String, text: String) {
            records[id] = CorpusContentRecord(
                id: id, revision: 1, digest: CorpusContentDigest.digest(text), text: text,
                filedAt: Date(timeIntervalSince1970: 1_000))
        }
        func failBatchReadsAfter(_ count: Int?) { batchReadsLeft = count }

        func record(for id: CorpusContentID) async throws -> CorpusContentRecord? { records[id] }
        func records(for ids: [CorpusContentID]) async throws -> [CorpusContentID: CorpusContentRecord] {
            batchReads += 1
            if let left = batchReadsLeft {
                if left == 0 { throw SourceFault() }
                batchReadsLeft = left - 1
            }
            return records.filter { ids.contains($0.key) }
        }
        func activeContentIDs() async throws -> [CorpusContentID] { records.keys.sorted() }
        func changes(since cursor: String?, limit: Int) async throws -> CorpusContentChangeBatch { .empty }

        struct SourceFault: Error {}
    }

    final class ReembedTransactionCounter: @unchecked Sendable {
        private let lock = NSLock()
        private var count = 0
        func bump() { lock.withLock { count += 1 } }
        func take() -> Int { lock.withLock { defer { count = 0 }; return count } }
    }

    final class TransactionWriteFlag: @unchecked Sendable {
        private let lock = NSLock()
        private var wrote = false

        func note(table: String) {
            guard table == "vectors" || table.hasPrefix("iix_")
                || table == "corpus_provider_coverage" || table == "corpus_index_state" else { return }
            lock.withLock { wrote = true }
        }

        var value: Bool { lock.withLock { wrote } }
    }

    struct CountingRowStore: RowStore {
        let inner: any RowStore
        let flag: TransactionWriteFlag

        func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
            flag.note(table: table)
            return try await inner.insert(table: table, values: values)
        }
        func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
            flag.note(table: table)
            return try await inner.upsert(table: table, values: values, conflictColumns: conflictColumns)
        }
        func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
            flag.note(table: table)
            return try await inner.update(table: table, values: values, where: predicate)
        }
        func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
            flag.note(table: table)
            return try await inner.delete(table: table, where: predicate)
        }
        func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?) async throws -> [StorageRow] {
            try await inner.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
        }
        func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?, columns: [String]?) async throws -> [StorageRow] {
            try await inner.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
        }
        func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
            try await inner.count(table: table, where: predicate)
        }
        func querySkipCorrupt(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?, columns: [String]?) async throws -> (rows: [StorageRow], skipped: Int) {
            try await inner.querySkipCorrupt(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
        }
        func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
            flag.note(table: table)
            return try await inner.insertSync(table: table, values: values)
        }
        func upsertSync(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
            flag.note(table: table)
            return try await inner.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
        }
        func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
            flag.note(table: table)
            return try await inner.deleteSync(table: table, where: predicate)
        }
    }

    struct FlaggingTransaction: StorageTransaction {
        let inner: any StorageTransaction
        let flag: TransactionWriteFlag
        var rowStore: any RowStore { CountingRowStore(inner: inner.rowStore, flag: flag) }
        var blobStore: any BlobStore { inner.blobStore }
        var auditLog: any AuditLog { inner.auditLog }
    }

    /// Counts successful transactions once when their row store invokes a write on
    /// `vectors`, `iix_*`, `corpus_provider_coverage` or `corpus_index_state`.
    /// Store-level writes and SynapseKit recovery's reads and generation/graph writes
    /// do not count, so background recovery cannot inflate the chunk count. A class
    /// preserves the shared vector store's storage identity in CorpusVectorStoreLookup.
    final class CountingStorage: Storage {
        let inner: SQLiteStorage
        let counter: ReembedTransactionCounter

        init(inner: SQLiteStorage, counter: ReembedTransactionCounter) {
            self.inner = inner
            self.counter = counter
        }

        var configuration: EstateConfiguration { inner.configuration }
        var rowStore: any RowStore { inner.rowStore }
        var blobStore: any BlobStore { inner.blobStore }
        var auditLog: any AuditLog { inner.auditLog }
        var observer: any StorageObserver { inner.observer }
        var datasetStore: any DatasetStore { inner.datasetStore }
        var encryptionPending: Bool { inner.encryptionPending }
        func open(schema: SchemaDeclaration) async throws { try await inner.open(schema: schema) }
        func openExisting(schema: SchemaDeclaration) async throws { try await inner.openExisting(schema: schema) }
        func tableExists(_ name: String) async throws -> Bool { try await inner.tableExists(name) }
        func hasNoTables() async throws -> Bool { try await inner.hasNoTables() }
        func close() async { await inner.close() }
        func transaction<T: Sendable>(isolation: IsolationLevel, _ block: @Sendable (any StorageTransaction) async throws -> T) async throws -> T {
            let flag = TransactionWriteFlag()
            let result = try await inner.transaction(isolation: isolation) { txn in
                try await block(FlaggingTransaction(inner: txn, flag: flag))
            }
            if flag.value { counter.bump() }
            return result
        }
        func transaction<T: Sendable>(_ block: @Sendable (any StorageTransaction) async throws -> T) async throws -> T {
            try await transaction(isolation: .readCommitted, block)
        }
        func withBulkWrites<T: Sendable>(_ body: @Sendable () async throws -> T) async throws -> T {
            try await inner.withBulkWrites(body)
        }
        func withDeferredCheckpoints<T: Sendable>(walPages: Int, _ body: @Sendable () async throws -> T) async throws -> T {
            try await inner.withDeferredCheckpoints(walPages: walPages, body)
        }
        func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
            try await inner.captureInventorySnapshot(limits: limits)
        }
        func currentSchemaVersion() async throws -> Int { try await inner.currentSchemaVersion() }
        func currentSchemaVersion(for kitID: String) async throws -> Int { try await inner.currentSchemaVersion(for: kitID) }
        func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion {
            try await inner.schemaLedgerVersion(for: kitID)
        }
        func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
            try await inner.renameSchemaKit(from: oldKitID, to: newKitID)
        }
        func migrate(to schema: SchemaDeclaration) async throws { try await inner.migrate(to: schema) }
    }

    static let words = ["harbour", "ferry", "tide", "lantern", "orchard", "winter", "market",
                         "copper", "bridge", "signal", "meadow", "engine"]

    func fill(_ source: BulkReembedTests.BulkSource, count: Int, salt: Int = 0) async {
        for i in 0..<count {
            // Two terms retain RI co-occurrence and a distinct document vocabulary.
            let text = Self.words[(i * 5 + salt) % Self.words.count] + " note\(i)"
            await source.put(id: String(format: "doc-%03d", i), text: text)
        }
    }

    func makeEngine(
        storage: any Storage, source: BulkReembedTests.BulkSource
    ) async throws -> CorpusContentEngine {
        try await CorpusContentEngine(
            storage: storage,
            configuration: try CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent),
            source: source,
            models: [.randomIndexing(provider: RandomIndexingProvider())])
    }

    static let now = Date(timeIntervalSinceReferenceDate: 23_000_000)

    /// Canonical text of every derived row: vectors (with payload bytes),
    /// coverage, and index-state checkpoints, sorted.
    func derivedRows(_ storage: any Storage) async throws -> [String] {
        var lines: [String] = []
        for row in try await storage.rowStore.query(
            table: "vectors", where: nil, orderBy: [], limit: nil, offset: nil) {
            guard case .text(let item)? = row["item_id"], case .int(let idx)? = row["vector_index"],
                  case .text(let model)? = row["model_id"], case .int(let gen)? = row["generation"],
                  case .blob(let bytes)? = row["payload"] else { continue }
            lines.append("v|\(item)|\(idx)|\(model)|\(gen)|\(bytes.hashValueStable)")
        }
        for row in try await storage.rowStore.query(
            table: "corpus_provider_coverage", where: nil, orderBy: [], limit: nil, offset: nil) {
            guard case .text(let id)? = row["content_id"], case .text(let model)? = row["model_id"],
                  case .text(let digest)? = row["basis_digest"] else { continue }
            lines.append("c|\(id)|\(model)|\(digest)")
        }
        for row in try await storage.rowStore.query(
            table: "corpus_index_state", where: nil, orderBy: [], limit: nil, offset: nil) {
            guard case .text(let id)? = row["content_id"], case .int(let rev)? = row["revision"],
                  case .text(let digest)? = row["digest"], case .bitmap(let bits)? = row["operational_bitmap"]
            else { continue }
            lines.append("s|\(id)|\(rev)|\(digest)|\(bits)")
        }
        return lines.sorted()
    }

    /// `updated_at` of every index-state checkpoint, by content id, as text.
    func checkpointStamps(_ storage: any Storage) async throws -> [String: String] {
        var out: [String: String] = [:]
        for row in try await storage.rowStore.query(
            table: "corpus_index_state", where: nil, orderBy: [], limit: nil, offset: nil) {
            guard case .text(let id)? = row["content_id"], let stamp = row["updated_at"] else { continue }
            out[id] = "\(stamp)"
        }
        return out
    }

    /// `updated_at` of every coverage row, by content id, as text.
    func coverageStamps(_ storage: any Storage) async throws -> [String: String] {
        var out: [String: String] = [:]
        for row in try await storage.rowStore.query(
            table: "corpus_provider_coverage", where: nil, orderBy: [], limit: nil, offset: nil) {
            guard case .text(let id)? = row["content_id"], let stamp = row["updated_at"] else { continue }
            out[id] = "\(stamp)"
        }
        return out
    }

    func makeScratchSQLiteStorage() throws -> SQLiteStorage {
        let url = TestScratch.directory
            .appendingPathComponent("corpuskit-bulk-\(UUID().uuidString).sqlite3")
        return try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
    }
}
