// CloudKitRowOpProbeStorage.swift: the row-operation probe storage the declared-reads, expunge-fence,
// drop-by-key and update-body-adoption tests share. One type whose Storage and RowStore forwarding runs past 150 lines.

import Foundation
import PersistenceKit
import SubstrateTypes

/// A storage that records the table and operation of every row operation, on
/// the storage and inside its transactions, and refuses the chosen
/// (table, operation) pairs with the `Refusal` it is given (`invalidQuery`
/// unless a test picks `constraintViolation`). Everything else forwards to
/// `base`. The Federation twin is `RowOpProbeStorage`.
final class CloudKitRowOpProbeStorage: Storage, @unchecked Sendable {
    /// One row operation of `RowStore`; the sync-tagged variants are their own case.
    enum Op: String, Sendable, CaseIterable {
        case insert, upsert, update, delete, query, count, insertSync, upsertSync, deleteSync
    }

    struct Call: Hashable, Sendable {
        let table: String
        let op: Op
    }

    /// The calls seen so far, in order, shared by every row store this storage hands out.
    final class Log: @unchecked Sendable {
        private let lock = NSLock()
        private var stored: [Call] = []
        func append(_ call: Call) { lock.lock(); stored.append(call); lock.unlock() }
        var calls: [Call] { lock.lock(); defer { lock.unlock() }; return stored }
        func calls(on table: String) -> [Call] { calls.filter { $0.table == table } }
    }

    /// The detail every refusal carries, so a test can tell the probe's
    /// refusal from any other storage error of the same case.
    static let refusalDetail = "table not declared on this storage instance (probe)"

    /// The error case a refused operation throws. The read-failure gates run
    /// under both: a refused read must keep a held record queued whatever its
    /// case, and only a refused applying write may drop it.
    enum Refusal: String, Sendable, CaseIterable {
        case invalidQuery, constraintViolation

        var error: StorageError {
            switch self {
            case .invalidQuery: return .invalidQuery(detail: CloudKitRowOpProbeStorage.refusalDetail)
            case .constraintViolation: return .constraintViolation(detail: CloudKitRowOpProbeStorage.refusalDetail)
            }
        }
    }

    let base: any Storage
    let refusals: Set<Call>
    let refusal: Refusal
    let log = Log()

    init(base: any Storage, refusing refusals: Set<Call> = [], answering refusal: Refusal = .invalidQuery) {
        self.base = base; self.refusals = refusals; self.refusal = refusal
    }

    /// Whether `error` is the probe's own refusal, in either case.
    static func isProbeRefusal(_ error: any Error) -> Bool {
        switch error as? StorageError {
        case .invalidQuery(let detail)?, .constraintViolation(let detail)?: return detail == refusalDetail
        default: return false
        }
    }

    struct Rows: RowStore {
        let base: any RowStore
        let refusals: Set<Call>
        let refusal: Refusal
        let log: Log

        private func check(_ table: String, _ op: Op) throws {
            let call = Call(table: table, op: op)
            log.append(call)
            if refusals.contains(call) { throw refusal.error }
        }

        func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
            try check(table, .insert); return try await base.insert(table: table, values: values)
        }
        func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
            try check(table, .upsert)
            return try await base.upsert(table: table, values: values, conflictColumns: conflictColumns)
        }
        func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
            try check(table, .update); return try await base.update(table: table, values: values, where: predicate)
        }
        func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
            try check(table, .delete); return try await base.delete(table: table, where: predicate)
        }
        func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                   limit: Int?, offset: Int?) async throws -> [StorageRow] {
            try check(table, .query)
            return try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
        }
        func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                   limit: Int?, offset: Int?, columns: [String]?) async throws -> [StorageRow] {
            try check(table, .query)
            return try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit,
                                        offset: offset, columns: columns)
        }
        func querySkipCorrupt(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                              limit: Int?, offset: Int?, columns: [String]?) async throws -> (rows: [StorageRow], skipped: Int) {
            try check(table, .query)
            return try await base.querySkipCorrupt(table: table, where: predicate, orderBy: orderBy, limit: limit,
                                                   offset: offset, columns: columns)
        }
        func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
            try check(table, .count); return try await base.count(table: table, where: predicate)
        }
        func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
            try check(table, .insertSync); return try await base.insertSync(table: table, values: values)
        }
        func upsertSync(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
            try check(table, .upsertSync)
            return try await base.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
        }
        func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
            try check(table, .deleteSync); return try await base.deleteSync(table: table, where: predicate)
        }
    }

    struct Transaction: StorageTransaction {
        let rowStore: any RowStore
        let blobStore: any BlobStore
        let auditLog: any AuditLog
    }

    var configuration: EstateConfiguration { base.configuration }
    var rowStore: any RowStore { Rows(base: base.rowStore, refusals: refusals, refusal: refusal, log: log) }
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
        try await base.transaction(isolation: isolation) { [refusals, refusal, log] txn in
            try await block(Transaction(rowStore: Rows(base: txn.rowStore, refusals: refusals, refusal: refusal, log: log),
                                        blobStore: txn.blobStore, auditLog: txn.auditLog))
        }
    }
}
