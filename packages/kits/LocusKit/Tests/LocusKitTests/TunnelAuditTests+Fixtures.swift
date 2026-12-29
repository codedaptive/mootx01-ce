// TunnelAuditTests+Fixtures.swift: the refusing Storage wrapper family TunnelAuditTests arms faults on, kept together:
// the fault, its switch, and the row store, audit log, transaction and storage that obey it
// (one wrapper family, 205 lines; the private row store, audit log and transaction serve only TunnelAuditStorage).

import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit
@testable import SubstrateLib

/// The fault a refusing storage or a failing observer throws. Tests compare the error the
/// caller sees with it, so a refusal is known to come from the injected fault.
enum TunnelAuditFault: Error, Equatable {
    case audit
    case rows
    case finish
}

/// Which tunnel write the storage refuses. A test arms it between calls.
final class TunnelAuditFaults: @unchecked Sendable {
    enum Refusal: Equatable, Sendable {
        /// The audit event whose row is this tunnel, on both the single and the batch route.
        case audit(rowID: UUID)
        /// Insert, upsert and update writes to the `tunnels` table.
        case tunnelRows
    }

    private let lock = NSLock()
    private var armed: Refusal?

    var refusal: Refusal? {
        lock.lock(); defer { lock.unlock() }
        return armed
    }

    func arm(_ refusal: Refusal?) {
        lock.lock(); defer { lock.unlock() }
        armed = refusal
    }
}

/// Row store that refuses the armed tunnel row writes and forwards everything else.
private struct TunnelAuditRows: RowStore {
    let inner: any RowStore
    let faults: TunnelAuditFaults

    private func refuseTunnelWrite(_ table: String) throws {
        guard table == "tunnels", faults.refusal == .tunnelRows else { return }
        throw TunnelAuditFault.rows
    }

    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try refuseTunnelWrite(table)
        return try await inner.insert(table: table, values: values)
    }

    func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        try refuseTunnelWrite(table)
        return try await inner.upsert(table: table, values: values, conflictColumns: conflictColumns)
    }

    func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
        try refuseTunnelWrite(table)
        return try await inner.update(table: table, values: values, where: predicate)
    }

    func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await inner.delete(table: table, where: predicate)
    }

    func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try refuseTunnelWrite(table)
        return try await inner.insertSync(table: table, values: values)
    }

    func upsertSync(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        try refuseTunnelWrite(table)
        return try await inner.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
    }

    func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await inner.deleteSync(table: table, where: predicate)
    }

    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
               limit: Int?, offset: Int?) async throws -> [StorageRow] {
        try await inner.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
    }

    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
               limit: Int?, offset: Int?, columns: [String]?) async throws -> [StorageRow] {
        try await inner.query(table: table, where: predicate, orderBy: orderBy,
                              limit: limit, offset: offset, columns: columns)
    }

    func querySkipCorrupt(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                          limit: Int?, offset: Int?, columns: [String]?) async throws -> (rows: [StorageRow], skipped: Int) {
        try await inner.querySkipCorrupt(table: table, where: predicate, orderBy: orderBy,
                                         limit: limit, offset: offset, columns: columns)
    }

    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        try await inner.count(table: table, where: predicate)
    }
}

/// Audit log that refuses the armed event on BOTH append routes, single and batch.
private struct TunnelAuditLog: AuditLog {
    let inner: any AuditLog
    let faults: TunnelAuditFaults

    func append(_ event: AuditEvent) async throws {
        try refuse([event])
        try await inner.append(event)
    }

    func appendBatch(_ events: [AuditEvent]) async throws {
        try refuse(events)
        try await inner.appendBatch(events)
    }

    func iterate(after: HLC?, rowID: UUID?, limit: Int) async throws -> [AuditEvent] {
        try await inner.iterate(after: after, rowID: rowID, limit: limit)
    }

    func eventsForRow(_ rowID: UUID) async throws -> [AuditEvent] {
        try await inner.eventsForRow(rowID)
    }

    func count() async throws -> Int {
        try await inner.count()
    }

    private func refuse(_ events: [AuditEvent]) throws {
        guard case .audit(let rowID)? = faults.refusal,
              events.contains(where: { $0.rowId == rowID }) else { return }
        throw TunnelAuditFault.audit
    }
}

/// Transaction view that hands the block the refusing row store and audit log.
private struct TunnelAuditTransaction: StorageTransaction {
    let inner: any StorageTransaction
    let faults: TunnelAuditFaults

    var rowStore: any RowStore { TunnelAuditRows(inner: inner.rowStore, faults: faults) }
    var blobStore: any BlobStore { inner.blobStore }
    var auditLog: any AuditLog { TunnelAuditLog(inner: inner.auditLog, faults: faults) }
}

/// Storage over a real backend whose row and audit writes, direct and transactional, obey the
/// armed fault. A class, so `installSourceMutationObserver(backing:)` sees the store's own storage.
final class TunnelAuditStorage: Storage, @unchecked Sendable {
    let inner: any Storage
    let faults = TunnelAuditFaults()

    init(inner: any Storage) {
        self.inner = inner
    }

    var configuration: EstateConfiguration { inner.configuration }
    var rowStore: any RowStore { TunnelAuditRows(inner: inner.rowStore, faults: faults) }
    var blobStore: any BlobStore { inner.blobStore }
    var auditLog: any AuditLog { TunnelAuditLog(inner: inner.auditLog, faults: faults) }
    var observer: any StorageObserver { inner.observer }

    func open(schema: SchemaDeclaration) async throws {
        try await inner.open(schema: schema)
    }

    func hasNoTables() async throws -> Bool { try await inner.hasNoTables() }

    func close() async {
        await inner.close()
    }

    func transaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        let faults = self.faults
        return try await inner.transaction(isolation: isolation) { txn in
            try await block(TunnelAuditTransaction(inner: txn, faults: faults))
        }
    }

    func currentSchemaVersion() async throws -> Int {
        try await inner.currentSchemaVersion()
    }

    func currentSchemaVersion(for kitID: String) async throws -> Int {
        try await inner.currentSchemaVersion(for: kitID)
    }

    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await inner.renameSchemaKit(from: oldKitID, to: newKitID)
    }

    func migrate(to schema: SchemaDeclaration) async throws {
        try await inner.migrate(to: schema)
    }
    func openExistingForUpgrade(schema: SchemaDeclaration) async throws { try await inner.openExistingForUpgrade(schema: schema) }
    func databaseHasUserTables() async throws -> Bool { try await inner.databaseHasUserTables() }
}
