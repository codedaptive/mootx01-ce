// SkewDropByKeyTests.swift
//
// `PendingSkewQueue.deleteEntries(tableName:rowKeys:in:sideTable:)` drops the
// held schema-skew records of `_ck_pending_skew` for one application table and
// a set of row keys, inside the caller's transaction. A receiver calls
// it so a held record of an erased source is never replayed.
//
// The gates pin: every held record of a named key goes (a key may hold several
// records under different HLCs) and nothing else does; a rolled-back
// transaction keeps them; unknown keys and an empty list drop nothing (an
// empty list touches no storage); a key stored in either port's spelling
// matches (Swift stores uppercase, Rust lowercase); and a storage error
// reaches the caller unchanged.
//
// Federation twins (`_fed_pending_skew`): `FedDropByKeyTests`. Rust twins carry
// the same names in snake_case.

import Testing
import Foundation
@testable import ConvergenceKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes

// MARK: - Helpers

/// InMemory storage with an `items` table and the CloudKit side schema.
private func makeStorage() async throws -> any Storage {
    let storage = InMemoryStorage(configuration: EstateConfiguration(
        estateID: UUID(), backend: .inMemory
    ))
    try await storage.open(schema: SchemaDeclaration(
        kitID: "TestApp",
        version: 1,
        tables: [
            TableDeclaration(name: "items", columns: [.uuid("id"), .text("name")], primaryKey: ["id"]),
        ]
    ))
    try await CKSideSchema.ensure(storage: storage)
    return storage
}

/// The fixed clock sample every hold in this file is stamped with.
private let holdNow = Date(timeIntervalSince1970: 1_767_225_600)

/// Hold a future-schema record for (`table`, `rowKey`) at HLC `time`.
private func hold(_ storage: any Storage, table: String, rowKey: UUID, time: Int64 = 1_000) async throws {
    let record = SyncRecord(
        table: table,
        event: .update,
        rowKey: rowKey,
        values: SyncValueMap(["name": .text("held")]),
        hlc: PackedHLC(HLC(physicalTime: time, logicalCount: 0, nodeID: 1)),
        schemaVersion: 2,
        kitID: "TestKit"
    )
    try await PendingSkewQueue.enqueue(record, to: storage, sideTable: CKSideSchema.pendingSkewTable, now: holdNow)
}

/// Every held (table_name, row_key) pair, one element per held row.
private func heldPairs(_ storage: any Storage) async throws -> [String] {
    let rows = try await storage.rowStore.query(table: CKSideSchema.pendingSkewTable, where: nil)
    return rows.compactMap { row -> String? in
        guard case .text(let table) = row["table_name"], case .text(let key) = row["row_key"] else { return nil }
        return "\(table)/\(key)"
    }.sorted()
}

/// The error a transaction block throws to force a rollback.
private struct ForcedRollback: Error {}

/// A storage that counts every row operation, on the storage and inside its
/// transactions, and refuses `deleteSync` on `refusedTable` with
/// `StorageError.invalidQuery(detail: refusalDetail)`. Everything else
/// forwards to `base`.
private final class SkewProbeStorage: Storage, @unchecked Sendable {
    static let refusalDetail = "deleteSync refused by the skew probe"

    final class Log: @unchecked Sendable {
        private let lock = NSLock()
        private var stored = 0
        func bump() { lock.lock(); stored += 1; lock.unlock() }
        var count: Int { lock.lock(); defer { lock.unlock() }; return stored }
    }

    struct Rows: RowStore {
        let base: any RowStore
        let refusedTable: String?
        let log: Log

        func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
            log.bump(); return try await base.insert(table: table, values: values)
        }
        func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
            log.bump(); return try await base.upsert(table: table, values: values, conflictColumns: conflictColumns)
        }
        func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
            log.bump(); return try await base.update(table: table, values: values, where: predicate)
        }
        func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
            log.bump(); return try await base.delete(table: table, where: predicate)
        }
        func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                   limit: Int?, offset: Int?) async throws -> [StorageRow] {
            log.bump()
            return try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
        }
        func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                   limit: Int?, offset: Int?, columns: [String]?) async throws -> [StorageRow] {
            log.bump()
            return try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit,
                                        offset: offset, columns: columns)
        }
        func querySkipCorrupt(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                              limit: Int?, offset: Int?, columns: [String]?) async throws -> (rows: [StorageRow], skipped: Int) {
            log.bump()
            return try await base.querySkipCorrupt(table: table, where: predicate, orderBy: orderBy, limit: limit,
                                                   offset: offset, columns: columns)
        }
        func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
            log.bump(); return try await base.count(table: table, where: predicate)
        }
        func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
            log.bump(); return try await base.insertSync(table: table, values: values)
        }
        func upsertSync(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
            log.bump()
            return try await base.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
        }
        func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
            log.bump()
            if table == refusedTable { throw StorageError.invalidQuery(detail: SkewProbeStorage.refusalDetail) }
            return try await base.deleteSync(table: table, where: predicate)
        }
    }

    struct Transaction: StorageTransaction {
        let rowStore: any RowStore
        let blobStore: any BlobStore
        let auditLog: any AuditLog
    }

    let base: any Storage
    let refusedTable: String?
    let log = Log()

    init(base: any Storage, refusingDeleteSyncOn refusedTable: String? = nil) {
        self.base = base; self.refusedTable = refusedTable
    }

    var configuration: EstateConfiguration { base.configuration }
    var rowStore: any RowStore { Rows(base: base.rowStore, refusedTable: refusedTable, log: log) }
    var blobStore: any BlobStore { base.blobStore }
    var auditLog: any AuditLog { base.auditLog }
    var observer: any StorageObserver { base.observer }
    var datasetStore: any DatasetStore { get throws { try base.datasetStore } }
    func open(schema: SchemaDeclaration) async throws { try await base.open(schema: schema) }
    func close() async { await base.close() }
    func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        try await base.captureInventorySnapshot(limits: limits)
    }
    func currentSchemaVersion() async throws -> Int { try await base.currentSchemaVersion() }
    func currentSchemaVersion(for kitID: String) async throws -> Int { try await base.currentSchemaVersion(for: kitID) }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await base.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    func migrate(to schema: SchemaDeclaration) async throws { try await base.migrate(to: schema) }
    func openExisting(schema: SchemaDeclaration) async throws { try await base.openExisting(schema: schema) }
    func openExistingForUpgrade(schema: SchemaDeclaration) async throws { try await base.openExistingForUpgrade(schema: schema) }
    func tableExists(_ name: String) async throws -> Bool { try await base.tableExists(name) }
    func transaction<T: Sendable>(isolation: IsolationLevel,
                                  _ block: @Sendable (any StorageTransaction) async throws -> T) async throws -> T {
        try await base.transaction(isolation: isolation) { [refusedTable, log] txn in
            try await block(Transaction(rowStore: Rows(base: txn.rowStore, refusedTable: refusedTable, log: log),
                                        blobStore: txn.blobStore, auditLog: txn.auditLog))
        }
    }
}

// MARK: - Suite

@Suite("PendingSkewQueue.deleteEntries drops held records by (table, row keys) in the caller's transaction")
struct SkewDropByKeyTests {

    @Test("every held record of the given keys is dropped, and nothing else")
    func skewDropByKeyDropsOnlyTheGivenKeys() async throws {
        let storage = try await makeStorage()
        let k1 = UUID(), k2 = UUID()
        try await hold(storage, table: "items", rowKey: k1, time: 1_000)
        try await hold(storage, table: "items", rowKey: k1, time: 2_000)
        try await hold(storage, table: "items", rowKey: k2)
        try await hold(storage, table: "other", rowKey: k1)
        #expect(try await heldPairs(storage).count == 4, "precondition: the two K1 holds are distinct entries")

        let dropped = try await storage.transaction { txn in
            try await PendingSkewQueue.deleteEntries(
                tableName: "items", rowKeys: [k1], in: txn, sideTable: CKSideSchema.pendingSkewTable)
        }

        #expect(dropped == 2)
        #expect(try await heldPairs(storage) == ["items/\(k2.uuidString)", "other/\(k1.uuidString)"].sorted())
    }

    @Test("a rolled-back transaction keeps the held records")
    func skewDropByKeyRollbackKeepsHeld() async throws {
        let storage = try await makeStorage()
        let k1 = UUID()
        try await hold(storage, table: "items", rowKey: k1)

        do {
            try await storage.transaction { txn in
                let dropped = try await PendingSkewQueue.deleteEntries(
                    tableName: "items", rowKeys: [k1], in: txn, sideTable: CKSideSchema.pendingSkewTable)
                #expect(dropped == 1, "the drop runs inside the block before the rollback")
                throw ForcedRollback()
            }
            Issue.record("the transaction block was expected to throw")
        } catch is ForcedRollback {}

        #expect(try await heldPairs(storage) == ["items/\(k1.uuidString)"])
    }

    @Test("unknown keys drop nothing, and an empty key list touches no storage")
    func skewDropByKeyUnknownKeysDropZero() async throws {
        let storage = try await makeStorage()
        let k1 = UUID()
        try await hold(storage, table: "items", rowKey: k1)

        let unknown = try await storage.transaction { txn in
            try await PendingSkewQueue.deleteEntries(
                tableName: "items", rowKeys: [UUID()], in: txn, sideTable: CKSideSchema.pendingSkewTable)
        }
        #expect(unknown == 0)

        let probe = SkewProbeStorage(base: storage)
        let empty = try await probe.transaction { txn in
            try await PendingSkewQueue.deleteEntries(
                tableName: "items", rowKeys: [], in: txn, sideTable: CKSideSchema.pendingSkewTable)
        }
        #expect(empty == 0)
        #expect(probe.log.count == 0, "an empty key list reaches no row operation")

        #expect(try await heldPairs(storage) == ["items/\(k1.uuidString)"])
    }

    @Test("a row key stored in the lowercase spelling matches")
    func skewDropByKeyMatchesEitherSpelling() async throws {
        let storage = try await makeStorage()
        let k1 = UUID()
        // Planted directly: enqueue writes the uppercase spelling, the Rust port the lowercase.
        _ = try await storage.rowStore.upsertSync(
            table: CKSideSchema.pendingSkewTable,
            values: [
                "id":             .uuid(UUID()),
                "table_name":     .text("items"),
                "row_key":        .text(k1.uuidString.lowercased()),
                "schema_version": .int(2),
                "received_at":    .text("2026-01-01T00:00:00Z"),
                "payload":        .blob(Data("{}".utf8)),
            ],
            conflictColumns: ["id"]
        )

        let dropped = try await storage.transaction { txn in
            try await PendingSkewQueue.deleteEntries(
                tableName: "items", rowKeys: [k1], in: txn, sideTable: CKSideSchema.pendingSkewTable)
        }

        #expect(dropped == 1)
        #expect(try await heldPairs(storage).isEmpty)
    }

    @Test("a storage error reaches the caller unchanged")
    func skewDropByKeyStorageErrorPropagates() async throws {
        let storage = try await makeStorage()
        let k1 = UUID()
        try await hold(storage, table: "items", rowKey: k1)
        let probe = SkewProbeStorage(base: storage, refusingDeleteSyncOn: CKSideSchema.pendingSkewTable)

        do {
            _ = try await probe.transaction { txn in
                try await PendingSkewQueue.deleteEntries(
                    tableName: "items", rowKeys: [k1], in: txn, sideTable: CKSideSchema.pendingSkewTable)
            }
            Issue.record("deleteEntries was expected to throw the probe's refusal")
        } catch let error as StorageError {
            guard case .invalidQuery(let detail) = error else {
                Issue.record("expected StorageError.invalidQuery, got \(error)")
                return
            }
            #expect(detail == SkewProbeStorage.refusalDetail)
        }
        #expect(try await heldPairs(storage) == ["items/\(k1.uuidString)"])
    }
}
