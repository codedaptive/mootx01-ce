import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitInMemory
@testable import CorpusKit
import CorpusKitTestSupport

extension InvertedIndexStoreTests {
    enum IndexStoreBackend: String, CaseIterable, Sendable, CustomTestStringConvertible {
        case inMemory, sqlite
        var testDescription: String { rawValue }
    }

    struct IndexRollback: Error {}

    func makeStorage(_ backend: IndexStoreBackend) async throws -> any Storage {
        let storage: any Storage
        switch backend {
        case .inMemory:
            storage = InMemoryStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .inMemory))
        case .sqlite:
            storage = try makeScratchStorage()
        }
        try await storage.open(schema: InvertedIndexStore.schemaDeclaration)
        return storage
    }

    func makeStore(_ backend: IndexStoreBackend) async throws -> (any Storage, InvertedIndexStore) {
        let storage = try await makeStorage(backend)
        let store = try await InvertedIndexStore.openForStorage(storage: storage)
        try await store.open()
        return (storage, store)
    }
    func makeCountedStoreWithTwoDocs(_ backend: IndexStoreBackend) async throws -> (any Storage, InvertedIndexStore, IIXDeleteCounter) {
        let counter = IIXDeleteCounter()
        let storage = DeleteCountingStorage(inner: try await makeStorage(backend), counter: counter)
        let store = try await InvertedIndexStore.openForStorage(storage: storage)
        try await store.open()
        try await store.index(itemID: "doc-1", tokens: Self.doc1V1)
        try await store.index(itemID: "doc-2", tokens: Self.doc2)
        #expect(try await termFreqRows(storage) == Self.firstIndexTermFreqs)
        return (storage, store, counter)
    }

    final class IIXDeleteCounter: @unchecked Sendable {
        private let lock = NSLock()
        private var direct = 0
        private var transactions = 0
        func noteDirect(table: String) {
            guard table.hasPrefix("iix_") else { return }
            lock.lock(); direct += 1; lock.unlock()
        }
        func noteTransaction() { lock.lock(); transactions += 1; lock.unlock() }
        var directDeletes: Int { lock.lock(); defer { lock.unlock() }; return direct }
        var iixDeleteTransactions: Int { lock.lock(); defer { lock.unlock() }; return transactions }
    }

    final class IIXDeleteFlag: @unchecked Sendable {
        private let lock = NSLock()
        private var deleted = false
        func note(table: String) {
            guard table.hasPrefix("iix_") else { return }
            lock.lock(); deleted = true; lock.unlock()
        }
        var value: Bool { lock.lock(); defer { lock.unlock() }; return deleted }
    }

    struct DeleteNotingRowStore: RowStore {
        let inner: any RowStore
        let noteDelete: @Sendable (String) -> Void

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
            noteDelete(table)
            return try await inner.delete(table: table, where: predicate)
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

    struct DeleteFlaggingTransaction: StorageTransaction {
        let inner: any StorageTransaction
        let flag: IIXDeleteFlag
        var rowStore: any RowStore {
            let flag = flag
            return DeleteNotingRowStore(inner: inner.rowStore, noteDelete: { flag.note(table: $0) })
        }
        var blobStore: any BlobStore { inner.blobStore }
        var auditLog: any AuditLog { inner.auditLog }
    }

    final class DeleteCountingStorage: Storage {
        let inner: any Storage
        let counter: IIXDeleteCounter

        init(inner: any Storage, counter: IIXDeleteCounter) {
            self.inner = inner
            self.counter = counter
        }

        var configuration: EstateConfiguration { inner.configuration }
        var rowStore: any RowStore {
            let counter = counter
            return DeleteNotingRowStore(inner: inner.rowStore, noteDelete: { counter.noteDirect(table: $0) })
        }
        var blobStore: any BlobStore { inner.blobStore }
        var auditLog: any AuditLog { inner.auditLog }
        var observer: any StorageObserver { inner.observer }
        var datasetStore: any DatasetStore { get throws { try inner.datasetStore } }
        func open(schema: SchemaDeclaration) async throws { try await inner.open(schema: schema) }
        func openExisting(schema: SchemaDeclaration) async throws { try await inner.openExisting(schema: schema) }
        func close() async { await inner.close() }
        func transaction<T: Sendable>(isolation: IsolationLevel, _ block: @Sendable (any StorageTransaction) async throws -> T) async throws -> T {
            let flag = IIXDeleteFlag()
            let result = try await inner.transaction(isolation: isolation) { txn in
                try await block(DeleteFlaggingTransaction(inner: txn, flag: flag))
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
}
