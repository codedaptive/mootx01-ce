import Foundation
import Testing
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

// Shared setup for the DerivationSyncStorageForwardingTests suite: the recording base storage and the
// hasNoTables() caller that keeps a thrown error as a value.

/// A base that records calls to the defaulted members under test. It delegates
/// to `base` except for fixed encryption-pending, audit-table and WAL checkpoint answers
/// and an optional injected no-tables outcome, so tests can distinguish forwarding from defaults.
final class RecordingStorage: Storage, @unchecked Sendable {
    let base: any Storage
    /// A controlled answer for `hasNoTables()`; `nil` forwards to `base`.
    let hasNoTablesOutcome: Result<Bool, StorageError>?
    private let lock = NSLock()
    private var recorded: [String] = []

    init(base: any Storage, hasNoTablesOutcome: Result<Bool, StorageError>? = nil) {
        self.base = base
        self.hasNoTablesOutcome = hasNoTablesOutcome
    }

    var calls: [String] { lock.lock(); defer { lock.unlock() }; return recorded }
    private func note(_ call: String) { lock.lock(); recorded.append(call); lock.unlock() }

    var configuration: EstateConfiguration { base.configuration }
    var rowStore: any RowStore { base.rowStore }
    var blobStore: any BlobStore { base.blobStore }
    var auditLog: any AuditLog { base.auditLog }
    var observer: any StorageObserver { base.observer }
    var datasetStore: any DatasetStore { get throws { try base.datasetStore } }
    func open(schema: SchemaDeclaration) async throws { try await base.open(schema: schema) }
    func openExisting(schema: SchemaDeclaration) async throws {
        note("openExisting \(schema.kitID)")
        try await base.openExisting(schema: schema)
    }
    func openExistingForUpgrade(schema: SchemaDeclaration) async throws {
        note("openExistingForUpgrade \(schema.kitID)")
        try await base.openExistingForUpgrade(schema: schema)
    }
    func databaseHasUserTables() async throws -> Bool {
        note("databaseHasUserTables")
        return try await base.databaseHasUserTables()
    }
    func tableExists(_ name: String) async throws -> Bool {
        note("tableExists \(name)")
        return try await base.tableExists(name)
    }
    func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion {
        note("schemaLedgerVersion \(kitID)")
        return try await base.schemaLedgerVersion(for: kitID)
    }
    func close() async { await base.close() }
    func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        try await base.captureInventorySnapshot(limits: limits)
    }
    func currentSchemaVersion() async throws -> Int { try await base.currentSchemaVersion() }
    func currentSchemaVersion(for kitID: String) async throws -> Int {
        try await base.currentSchemaVersion(for: kitID)
    }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await base.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    func migrate(to schema: SchemaDeclaration) async throws { try await base.migrate(to: schema) }
    /// Records the call, then answers the injected outcome, or the base's when none is set.
    func hasNoTables() async throws -> Bool {
        note("hasNoTables")
        if let hasNoTablesOutcome { return try hasNoTablesOutcome.get() }
        return try await base.hasNoTables()
    }
    /// True, the opposite of the protocol default, so a test can tell the
    /// base's answer from the default's.
    var encryptionPending: Bool {
        note("encryptionPending")
        return true
    }
    func transaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        try await base.transaction(isolation: isolation, block)
    }
    func withBulkWrites<T: Sendable>(_ body: @Sendable () async throws -> T) async throws -> T {
        note("withBulkWrites")
        return try await base.withBulkWrites(body)
    }
    func checkpointWAL(mode: WalCheckpointMode) async throws -> WalCheckpointResult {
        note("checkpointWAL \(mode)")
        return WalCheckpointResult(busy: true, log: 7, checkpointed: 3)
    }
    func withDeferredCheckpoints<T: Sendable>(
        walPages: Int, _ body: @Sendable () async throws -> T
    ) async throws -> T {
        note("withDeferredCheckpoints \(walPages)")
        return try await base.withDeferredCheckpoints(walPages: walPages, body)
    }
    func withBulkWrites<T: Sendable>(
        options: BulkWriteOptions, _ body: @Sendable () async throws -> T
    ) async throws -> T {
        note("withBulkWrites options relaxesDurability=\(options.relaxesDurability)")
        return try await base.withBulkWrites(options: options, body)
    }
    /// True, the opposite of the protocol default's `featureGated` throw, so a
    /// test can tell the base's answer from the default's.
    func auditTableExists() async throws -> Bool {
        note("auditTableExists")
        return true
    }
    func withIndicesDropped<T: Sendable>(
        _ names: [String], _ body: @Sendable () async throws -> T
    ) async throws -> T {
        note("withIndicesDropped \(names.joined(separator: ","))")
        return try await base.withIndicesDropped(names, body)
    }
}

extension DerivationSyncStorageForwardingTests {
    /// Calls `hasNoTables()` through `wrapper` and keeps a thrown error as a value,
    /// so a refused call fails an assertion instead of escaping the test.
    func hasNoTablesThrough(_ wrapper: any Storage) async -> Result<Bool, any Error> {
        do { return .success(try await wrapper.hasNoTables()) } catch { return .failure(error) }
    }
}
