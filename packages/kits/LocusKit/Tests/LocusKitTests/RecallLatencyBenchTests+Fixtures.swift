// RecallLatencyBenchTests+Fixtures.swift: the drawers-read counting storage for RecallLatencyBenchTests, one Storage wrapper family kept together (154 lines).

import Testing
import Foundation
import PersistenceKit
@testable import LocusKit

/// Counts returned drawers rows only inside an explicit measurement interval.
/// The lock protects both the interval flag and counts across async work.
final class RecallDrawerReads: @unchecked Sendable {
    private let lock = NSLock()
    private var on = false
    private var counted = (calls: 0, rows: 0)

    /// Record a drawers query only while recall measurement is active.
    func record(_ table: String, rows: Int) {
        guard table == "drawers" else { return }
        lock.withLock {
            if on {
                counted.calls += 1
                counted.rows += rows
            }
        }
    }

    /// Measure just the supplied work, excluding estate creation and capture setup.
    func measure<T: Sendable>(_ work: () async throws -> T) async throws -> (T, (calls: Int, rows: Int)) {
        lock.withLock { counted = (0, 0); on = true }
        defer { lock.withLock { on = false } }
        let value = try await work()
        return (value, lock.withLock { counted })
    }
}

/// Forwards storage operations while exposing a drawers-counting row store.
/// Wrapped storage is Sendable; the counter synchronizes its mutable state.
final class RecallCountingStorage: Storage, Sendable {
    let inner: any Storage
    let reads = RecallDrawerReads()

    /// Wrap the backend shared by the estate and its drawer store.
    init(_ inner: any Storage) { self.inner = inner }

    var configuration: EstateConfiguration { inner.configuration }
    var rowStore: any RowStore { RecallCountingRows(base: inner.rowStore, reads: reads) }
    var blobStore: any BlobStore { inner.blobStore }
    var auditLog: any AuditLog { inner.auditLog }
    var observer: any StorageObserver { inner.observer }
    var datasetStore: any DatasetStore { get throws { try inner.datasetStore } }
    var encryptionPending: Bool { inner.encryptionPending }

    /// Forward schema creation and registration to the backend.
    func open(schema: SchemaDeclaration) async throws { try await inner.open(schema: schema) }
    /// Forward read-only schema registration to the backend.
    func openExisting(schema: SchemaDeclaration) async throws { try await inner.openExisting(schema: schema) }
    func openExistingForUpgrade(schema: SchemaDeclaration) async throws { try await inner.openExistingForUpgrade(schema: schema) }
    func databaseHasUserTables() async throws -> Bool { try await inner.databaseHasUserTables() }
    /// Forward physical table lookup to the backend.
    func tableExists(_ name: String) async throws -> Bool { try await inner.tableExists(name) }
    /// Preserve the backend's database-emptiness check.
    func hasNoTables() async throws -> Bool { try await inner.hasNoTables() }
    /// Forward the per-kit schema ledger lookup.
    func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion {
        try await inner.schemaLedgerVersion(for: kitID)
    }
    /// Close the wrapped backend.
    func close() async { await inner.close() }
    /// Preserve backend transaction semantics without counting setup writes.
    func transaction<T: Sendable>(isolation: IsolationLevel,
                                  _ block: @Sendable (any StorageTransaction) async throws -> T) async throws -> T {
        try await inner.transaction(isolation: isolation, block)
    }
    /// Preserve the backend's bulk-write checkpoint policy.
    func withBulkWrites<T: Sendable>(_ body: @Sendable () async throws -> T) async throws -> T {
        try await inner.withBulkWrites(body)
    }
    /// Preserve the backend's deferred-checkpoint policy.
    func withDeferredCheckpoints<T: Sendable>(
        walPages: Int, _ body: @Sendable () async throws -> T
    ) async throws -> T {
        try await inner.withDeferredCheckpoints(walPages: walPages, body)
    }
    /// Forward bounded inventory snapshots to the backend.
    func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        try await inner.captureInventorySnapshot(limits: limits)
    }
    /// Read the backend's global schema version.
    func currentSchemaVersion() async throws -> Int { try await inner.currentSchemaVersion() }
    /// Read the backend's per-kit schema version.
    func currentSchemaVersion(for kitID: String) async throws -> Int {
        try await inner.currentSchemaVersion(for: kitID)
    }
    /// Forward schema-kit renames to the backend.
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await inner.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    /// Forward schema migrations to the backend.
    func migrate(to schema: SchemaDeclaration) async throws { try await inner.migrate(to: schema) }
}

/// Preserves row-store operations and counts returned drawers rows at the read boundary.
private struct RecallCountingRows: RowStore {
    let base: any RowStore
    let reads: RecallDrawerReads

    /// Forward inserts without counting writes as recall reads.
    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await base.insert(table: table, values: values)
    }
    /// Forward upserts with their conflict columns intact.
    func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        try await base.upsert(table: table, values: values, conflictColumns: conflictColumns)
    }
    /// Forward updates without altering their predicate.
    func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
        try await base.update(table: table, values: values, where: predicate)
    }
    /// Forward deletes without altering their predicate.
    func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await base.delete(table: table, where: predicate)
    }
    /// Preserve sync-origin tagging for inserts.
    func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await base.insertSync(table: table, values: values)
    }
    /// Preserve sync-origin tagging for upserts.
    func upsertSync(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        try await base.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
    }
    /// Preserve sync-origin tagging for deletes.
    func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await base.deleteSync(table: table, where: predicate)
    }
    /// Count returned drawers rows from unprojected queries.
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?) async throws -> [StorageRow] {
        let rows = try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
        reads.record(table, rows: rows.count)
        return rows
    }
    /// Count returned drawers rows while preserving column projection.
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?, columns: [String]?) async throws -> [StorageRow] {
        let rows = try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
        reads.record(table, rows: rows.count)
        return rows
    }
    /// Count clean drawers rows while preserving corrupt-row skipping.
    func querySkipCorrupt(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?, columns: [String]?) async throws -> (rows: [StorageRow], skipped: Int) {
        let result = try await base.querySkipCorrupt(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
        reads.record(table, rows: result.rows.count)
        return result
    }
    /// Forward aggregate counts without treating them as returned drawer rows.
    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        try await base.count(table: table, where: predicate)
    }
}
