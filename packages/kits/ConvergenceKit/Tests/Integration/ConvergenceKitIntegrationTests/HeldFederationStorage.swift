import Foundation
import ConvergenceKitFederation
import PersistenceKit

final class HeldFederationStorage: Storage, Sendable {
    actor Gate {
        var first = true
        var continuation: CheckedContinuation<Void, Never>?
        let reached: AsyncStream<Void>
        let signal: AsyncStream<Void>.Continuation
        init() { (reached, signal) = AsyncStream.makeStream() }
        func hold() async {
            guard first else { return }
            first = false
            await withCheckedContinuation { continuation = $0; signal.yield() }
        }
        func wait() async { for await _ in reached { break } }
        func release() { continuation?.resume(); continuation = nil }
    }
    private struct Rows: RowStore {
        let base: any RowStore
        let gate: Gate
        func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
            try await base.insert(table: table, values: values)
        }
        func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
            try await base.upsert(table: table, values: values, conflictColumns: conflictColumns)
        }
        func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
            try await base.update(table: table, values: values, where: predicate)
        }
        func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
            try await base.delete(table: table, where: predicate)
        }
        func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?) async throws -> [StorageRow] {
            try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
        }
        func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
            if table == FederationSyncEngine.outboxTable { await gate.hold() }
            return try await base.count(table: table, where: predicate)
        }
    }
    let base: any Storage
    let gate = Gate()
    init(_ base: any Storage) { self.base = base }
    var configuration: EstateConfiguration { base.configuration }
    var rowStore: any RowStore { Rows(base: base.rowStore, gate: gate) }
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
    func transaction<T: Sendable>(isolation: IsolationLevel, _ block: @Sendable (any StorageTransaction) async throws -> T) async throws -> T {
        try await base.transaction(isolation: isolation, block)
    }
}
