// ReindexBatchTransactionTests.swift
//
// The forced reindex path writes a batch's BM25 rows inside ONE storage
// transaction, as the queue-drain path does. The proof has two halves. A
// storage wrapper counts every insert or upsert to an `iix_` table that
// arrives through the store's own row store, which is where a write outside
// any transaction lands; a bracketed batch writes through the transaction's
// row store instead, so that count reads zero. The wrapper also counts the
// transactions that wrote `iix_` rows, which catches a batch split into one
// transaction per record (what `InvertedIndexStore.index` does on its own
// when given no row store). The postings must still exist afterwards.
//
// Failure mode: the bracket lost on the reindex path. On a benchmark
// estate's retrain tail: 15.7M term rows, one fsynced commit each, no batch
// complete in 45 minutes.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import CorpusKitProviders
import CorpusKitTestSupport
@testable import CorpusKit

/// Counts inverted-index writes that bypass a transaction, and the
/// transactions that wrote inverted-index rows.
private final class AutocommitCounter: @unchecked Sendable {
    private let lock = NSLock()
    private var count = 0
    private var transactions = 0
    func note(table: String) {
        guard table.hasPrefix("iix_") else { return }
        lock.lock(); count += 1; lock.unlock()
    }
    func noteTransaction() {
        lock.lock(); transactions += 1; lock.unlock()
    }
    /// `iix_` inserts and upserts through the store-level row store.
    var value: Int { lock.lock(); defer { lock.unlock() }; return count }
    /// Transactions whose row store received at least one `iix_` write.
    var iixTransactions: Int { lock.lock(); defer { lock.unlock() }; return transactions }
}

/// Marks that a transaction's row store received an `iix_` write.
private final class TransactionWriteFlag: @unchecked Sendable {
    private let lock = NSLock()
    private var wrote = false
    func note(table: String) {
        guard table.hasPrefix("iix_") else { return }
        lock.lock(); wrote = true; lock.unlock()
    }
    var value: Bool { lock.lock(); defer { lock.unlock() }; return wrote }
}

private struct CountingRowStore: RowStore {
    let inner: any RowStore
    let note: @Sendable (String) -> Void

    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        note(table)
        return try await inner.insert(table: table, values: values)
    }
    func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        note(table)
        return try await inner.upsert(table: table, values: values, conflictColumns: conflictColumns)
    }
    func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
        try await inner.update(table: table, values: values, where: predicate)
    }
    func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await inner.delete(table: table, where: predicate)
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?) async throws -> [StorageRow] {
        try await inner.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
    }
    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        try await inner.count(table: table, where: predicate)
    }
    func querySkipCorrupt(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?, columns: [String]?) async throws -> (rows: [StorageRow], skipped: Int) {
        try await inner.querySkipCorrupt(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
    }
}

/// A transaction whose row store marks `iix_` writes on `flag`.
private struct FlaggingTransaction: StorageTransaction {
    let inner: any StorageTransaction
    let flag: TransactionWriteFlag
    var rowStore: any RowStore {
        let flag = flag
        return CountingRowStore(inner: inner.rowStore, note: { flag.note(table: $0) })
    }
    var blobStore: any BlobStore { inner.blobStore }
    var auditLog: any AuditLog { inner.auditLog }
}

/// Forwards everything to the real storage. The store-level row store counts
/// its `iix_` writes as bypassing writes; a transaction's row store does not,
/// and each transaction that wrote `iix_` rows is counted once when it ends.
/// A class, not a struct: `CorpusVectorStoreLookup` refuses a non-class storage, and the
/// shared VectorStore is keyed on this wrapper's instance.
private final class CountingStorage: Storage {
    let inner: any Storage
    let counter: AutocommitCounter

    init(inner: any Storage, counter: AutocommitCounter) {
        self.inner = inner
        self.counter = counter
    }

    var configuration: EstateConfiguration { inner.configuration }
    var rowStore: any RowStore {
        let counter = counter
        return CountingRowStore(inner: inner.rowStore, note: { counter.note(table: $0) })
    }
    var blobStore: any BlobStore { inner.blobStore }
    var auditLog: any AuditLog { inner.auditLog }
    var observer: any StorageObserver { inner.observer }
    var datasetStore: any DatasetStore { get throws { try inner.datasetStore } }
    func open(schema: SchemaDeclaration) async throws { try await inner.open(schema: schema) }
    func openExisting(schema: SchemaDeclaration) async throws { try await inner.openExisting(schema: schema) }
    func close() async { await inner.close() }
    func transaction<T: Sendable>(isolation: IsolationLevel, _ block: @Sendable (any StorageTransaction) async throws -> T) async throws -> T {
        let flag = TransactionWriteFlag()
        let result = try await inner.transaction(isolation: isolation) { txn in
            try await block(FlaggingTransaction(inner: txn, flag: flag))
        }
        if flag.value { counter.noteTransaction() }
        return result
    }
    func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        try await inner.captureInventorySnapshot(limits: limits)
    }
    func currentSchemaVersion() async throws -> Int { try await inner.currentSchemaVersion() }
    func currentSchemaVersion(for kitID: String) async throws -> Int { try await inner.currentSchemaVersion(for: kitID) }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await inner.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    func migrate(to schema: SchemaDeclaration) async throws { try await inner.migrate(to: schema) }
}

private actor MemorySource: CorpusContentSource {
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

@Suite("forced reindex writes a batch's BM25 rows in one transaction", .serialized, .scratchDirectory)
struct ReindexBatchTransactionTests {

    /// The INTERFACE rollback contract requires invalidation after a joined write;
    /// Rust's content_engine/index_whole_content_batch.rs:286 invalidates after the slice transaction.
    @Test("a rolled-back reindex slice does not serve its keyword postings")
    func rolledBackReindexSliceDoesNotServePostings() async throws {
        let base = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory, residencyHint: .ramResident))
        let storage = CorpusErasureFaultStorage(wrapping: base)
        try await migrateStandaloneProfile(storage)
        defer { Task { await storage.close() } }
        let source = MemorySource()
        await source.put(id: "kept", text: "stable words")
        let engine = try await CorpusContentEngine(
            storage: storage,
            configuration: try CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent),
            source: source, models: [.deterministic])
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        try await engine.reindex(now: now)
        #expect(try await engine.bm25TopK(query: "stable", limit: 5).map(\.id) == ["kept"])

        await source.put(id: "phantom-doc", text: "phantom words")
        storage.armUpserts(table: "corpus_index_state")
        do {
            try await engine.reindex(now: now)
            Issue.record("the slice checkpoint write must fail")
        } catch {
            #expect(storage.faultCount == 1)
        }
        storage.disarm()

        #expect(try await engine.bm25TopK(query: "phantom", limit: 5).isEmpty)
        #expect(try await engine.bm25TopK(query: "stable", limit: 5).map(\.id) == ["kept"])
    }

    @Test("no inverted-index write reaches the store outside a transaction, the batch is one transaction, and the postings exist afterwards")
    func bm25RowsAreBracketed() async throws {
        let counter = AutocommitCounter()
        let storage = CountingStorage(inner: try await runBlockingTestWork { try makeScratchStorage() }, counter: counter)
        let source = MemorySource()
        for i in 0..<6 {
            await source.put(id: "doc-\(i)", text: "alpha record\(i)")
        }
        let config = try CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent)
        let engine = try await CorpusContentEngine(
            storage: storage, configuration: config, source: source,
            models: [.randomIndexing(provider: RandomIndexingProvider())])
        defer { Task { await storage.close() } }

        try await engine.reindex(now: Date(timeIntervalSince1970: 1_700_000_000))

        #expect(counter.value == 0, "BM25 inserts on the reindex path must ride the batch transaction")
        // Six records fit one reindex batch, so their postings commit together.
        #expect(counter.iixTransactions == 1, "the reindex batch's BM25 rows must commit in one transaction, not one per record")
        let doclens = try await storage.rowStore.count(table: "iix_doclens", where: nil)
        #expect(doclens == 6)
        let terms = try await storage.rowStore.count(table: "iix_termfreqs", where: nil)
        #expect(terms > 6)
    }

    @Test("the queue drain writes its keyword rows inside a transaction, never per record")
    func queueDrainBm25RowsAreBracketed() async throws {
        let counter = AutocommitCounter()
        let storage = CountingStorage(inner: try await runBlockingTestWork { try makeScratchStorage() }, counter: counter)
        let source = MemorySource()
        var changes: [(change: CorpusContentChange, cursor: String?, writeInstant: Date)] = []
        for i in 0..<6 {
            let id = "drain-\(i)"
            let text = "alpha drain\(i)"
            await source.put(id: id, text: text)
            changes.append((
                .upsert(id: id, revision: 1, digest: CorpusContentDigest.digest(text)),
                nil, Date(timeIntervalSince1970: 1_700_000_000 + Double(i))))
        }
        let config = try CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent)
        let engine = try await CorpusContentEngine(
            storage: storage, configuration: config, source: source,
            models: [.randomIndexing(provider: RandomIndexingProvider())])
        defer { Task { await storage.close() } }

        try await engine.mountIngestQueue()
        let queue = try #require(await engine.ingestQueue)
        let completions = try queueTerminalEvents(queue)
        try await engine.enqueueChangeBatch(changes)
        try await awaitTerminalJobs(completions, count: changes.count, stream: CorpusContentEngine.encodeStreamID)
        await engine.dropIngestQueue()

        #expect(counter.value == 0, "queue-drain BM25 inserts must ride the batch transaction")
        // How many passes the drain takes is the scheduler's choice, but one
        // transaction per record (six) means the batch bracket was lost.
        #expect(counter.iixTransactions >= 1)
        #expect(counter.iixTransactions < 6, "queue-drain BM25 rows must not commit one transaction per record")
        let doclens = try await storage.rowStore.count(table: "iix_doclens", where: nil)
        #expect(doclens == 6)
    }
}
