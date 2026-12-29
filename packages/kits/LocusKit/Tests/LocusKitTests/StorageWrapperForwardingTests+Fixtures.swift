// StorageWrapperForwardingTests+Fixtures.swift: the RecordingStorage test double the tests of StorageWrapperForwardingTests share.

import Foundation
import Testing
import PersistenceKit
import PersistenceKitInMemory
@testable import LocusKit

/// Every field differs from `WalCheckpointResult.noWAL`, so a wrapper that
/// falls back to the protocol default cannot produce it.
private let checkpointAnswer = WalCheckpointResult(busy: true, log: 7, checkpointed: 5)

extension StorageWrapperForwardingTests {

    final class RecordingStorage: Storage, @unchecked Sendable {
        let base: any Storage
        /// The answer the double gives for `encryptionPending`. A wrapper that
        /// forwards it returns this value; the protocol default would return false.
        let encryptionPending: Bool
        /// An optional scripted answer or error for `hasNoTables()`; nil forwards
        /// the real base's fact. A wrapper must preserve either outcome unchanged.
        let hasNoTablesOutcome: Result<Bool, StorageError>?
        let auditTableExistsOutcome: Result<Bool, StorageError>?
        let databaseHasUserTablesOutcome: Result<Bool, StorageError>?
        let openExistingForUpgradeOutcome: Result<Void, StorageError>?
        private let lock = NSLock()
        private var recorded: [String] = []

        init(base: any Storage, encryptionPending: Bool = false,
             hasNoTablesOutcome: Result<Bool, StorageError>? = nil,
             auditTableExistsOutcome: Result<Bool, StorageError>? = nil,
             databaseHasUserTablesOutcome: Result<Bool, StorageError>? = nil,
             openExistingForUpgradeOutcome: Result<Void, StorageError>? = nil) {
            self.base = base
            self.encryptionPending = encryptionPending
            self.hasNoTablesOutcome = hasNoTablesOutcome
            self.auditTableExistsOutcome = auditTableExistsOutcome
            self.databaseHasUserTablesOutcome = databaseHasUserTablesOutcome
            self.openExistingForUpgradeOutcome = openExistingForUpgradeOutcome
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
            note("openExisting")
            try await base.openExisting(schema: schema)
        }
        func openExistingForUpgrade(schema: SchemaDeclaration) async throws {
            note("openExistingForUpgrade \(schema.kitID)")
            guard let openExistingForUpgradeOutcome else {
                return try await base.openExistingForUpgrade(schema: schema)
            }
            try openExistingForUpgradeOutcome.get()
        }
        func tableExists(_ name: String) async throws -> Bool {
            note("tableExists \(name)")
            return try await base.tableExists(name)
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
        func withBulkWrites<T: Sendable>(
            options: BulkWriteOptions, _ body: @Sendable () async throws -> T
        ) async throws -> T {
            note("withBulkWrites relaxesDurability=\(options.relaxesDurability)")
            return try await base.withBulkWrites(options: options, body)
        }
        func withDeferredCheckpoints<T: Sendable>(
            walPages: Int, _ body: @Sendable () async throws -> T
        ) async throws -> T {
            note("withDeferredCheckpoints \(walPages)")
            return try await base.withDeferredCheckpoints(walPages: walPages, body)
        }
        func checkpointWAL(mode: WalCheckpointMode) async throws -> WalCheckpointResult {
            note("checkpointWAL \(mode)")
            return checkpointAnswer
        }
        func withIndicesDropped<T: Sendable>(
            _ names: [String], _ body: @Sendable () async throws -> T
        ) async throws -> T {
            note("withIndicesDropped \(names.joined(separator: ","))")
            return try await base.withIndicesDropped(names, body)
        }
        func hasNoTables() async throws -> Bool {
            note("hasNoTables")
            guard let hasNoTablesOutcome else { return try await base.hasNoTables() }
            return try hasNoTablesOutcome.get()
        }
        func auditTableExists() async throws -> Bool {
            note("auditTableExists")
            guard let auditTableExistsOutcome else { return try await base.auditTableExists() }
            return try auditTableExistsOutcome.get()
        }
        func databaseHasUserTables() async throws -> Bool {
            note("databaseHasUserTables")
            guard let databaseHasUserTablesOutcome else { return try await base.databaseHasUserTables() }
            return try databaseHasUserTablesOutcome.get()
        }
    }
}
