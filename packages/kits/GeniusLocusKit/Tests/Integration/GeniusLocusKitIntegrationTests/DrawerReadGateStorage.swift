import Foundation
import IntellectusLib
import PersistenceKit

// Arm synchronously from the mounted metric; only the next drawer read parks.
final class DrawerReadGate: @unchecked Sendable {
    private let lock = NSLock()
    private var armed = false
    private var waiter: CheckedContinuation<Void, Never>?
    let parked: AsyncStream<Void>
    private let signal: AsyncStream<Void>.Continuation

    init() {
        (parked, signal) = AsyncStream.makeStream()
    }

    func arm() { lock.withLock { armed = true } }

    func waitIfArmed() async {
        await withCheckedContinuation { continuation in
            lock.lock()
            if armed {
                armed = false
                waiter = continuation
                signal.yield()
                lock.unlock()
            } else {
                lock.unlock()
                continuation.resume()
            }
        }
    }

    func release() {
        let pending = lock.withLock {
            let pending = waiter
            waiter = nil
            return pending
        }
        pending?.resume()
    }
}

final class MountedGateSink: StatsSink, @unchecked Sendable {
    let estateID: String
    let gate: DrawerReadGate
    let samples = CapturingSink()

    init(estateID: String, gate: DrawerReadGate) {
        self.estateID = estateID
        self.gate = gate
    }

    func receive(_ sample: StatSample) {
        samples.receive(sample)
        if case let .metric(name, _, tags, _) = sample,
           name == "geniuslocus.estate.mount_state_transition",
           tags["estate_id"] == estateID, tags["state"] == "mounted" {
            gate.arm()
        }
    }
}

struct DrawerReadGateStorage: Storage {
    let base: any Storage
    let gate: DrawerReadGate
    var configuration: EstateConfiguration { base.configuration }
    var rowStore: any RowStore { DrawerGateRows(base: base.rowStore, gate: gate) }
    var blobStore: any BlobStore { base.blobStore }
    var auditLog: any AuditLog { base.auditLog }
    var observer: any StorageObserver { base.observer }
    var datasetStore: any DatasetStore { get throws { try base.datasetStore } }
    var encryptionPending: Bool { base.encryptionPending }
    func open(schema: SchemaDeclaration) async throws { try await base.open(schema: schema) }
    func openExisting(schema: SchemaDeclaration) async throws { try await base.openExisting(schema: schema) }
    func tableExists(_ name: String) async throws -> Bool { try await base.tableExists(name) }
    func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion { try await base.schemaLedgerVersion(for: kitID) }
    func hasNoTables() async throws -> Bool { try await base.hasNoTables() }
    func close() async { await base.close() }
    func transaction<T: Sendable>(isolation: IsolationLevel, _ block: @Sendable (any StorageTransaction) async throws -> T) async throws -> T {
        try await base.transaction(isolation: isolation, block)
    }
    func withBulkWrites<T: Sendable>(_ body: @Sendable () async throws -> T) async throws -> T {
        try await base.withBulkWrites(body)
    }
    func withDeferredCheckpoints<T: Sendable>(walPages: Int, _ body: @Sendable () async throws -> T) async throws -> T {
        try await base.withDeferredCheckpoints(walPages: walPages, body)
    }
    func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        try await base.captureInventorySnapshot(limits: limits)
    }
    func currentSchemaVersion() async throws -> Int { try await base.currentSchemaVersion() }
    func currentSchemaVersion(for kitID: String) async throws -> Int { try await base.currentSchemaVersion(for: kitID) }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await base.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    func migrate(to schema: SchemaDeclaration) async throws { try await base.migrate(to: schema) }
}

private struct DrawerGateRows: RowStore {
    let base: any RowStore
    let gate: DrawerReadGate
    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle { try await base.insert(table: table, values: values) }
    func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        try await base.upsert(table: table, values: values, conflictColumns: conflictColumns)
    }
    func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
        try await base.update(table: table, values: values, where: predicate)
    }
    func delete(table: String, where predicate: StoragePredicate) async throws -> Int { try await base.delete(table: table, where: predicate) }
    func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle { try await base.insertSync(table: table, values: values) }
    func upsertSync(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        try await base.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
    }
    func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int { try await base.deleteSync(table: table, where: predicate) }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?) async throws -> [StorageRow] {
        if table == "drawers" { await gate.waitIfArmed() }
        return try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?, columns: [String]?) async throws -> [StorageRow] {
        if table == "drawers" { await gate.waitIfArmed() }
        return try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
    }
    func querySkipCorrupt(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?, columns: [String]?) async throws -> (rows: [StorageRow], skipped: Int) {
        if table == "drawers" { await gate.waitIfArmed() }
        return try await base.querySkipCorrupt(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
    }
    func count(table: String, where predicate: StoragePredicate?) async throws -> Int { try await base.count(table: table, where: predicate) }
}
