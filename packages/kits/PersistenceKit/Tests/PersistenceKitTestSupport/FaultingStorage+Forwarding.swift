// FaultingStorage+Forwarding.swift

import Foundation
import PersistenceKit

extension FaultingStorage {
    public func open(schema: SchemaDeclaration) async throws {
        try await inner.open(schema: schema)
    }

    /// Forward read-only registration unchanged; the armed fault affects queries only.
    public func openExisting(schema: SchemaDeclaration) async throws {
        try await inner.openExisting(schema: schema)
    }

    public func openExistingForUpgrade(schema: SchemaDeclaration) async throws {
        try await inner.openExistingForUpgrade(schema: schema)
    }

    /// Forwarded: the armed fault is query-side only, so a catalog existence
    /// check is never faulted.
    public func tableExists(_ name: String) async throws -> Bool {
        try await inner.tableExists(name)
    }

    /// Forwarded: the armed fault is query-side only, so the audit-table
    /// catalog check is never faulted.
    public func auditTableExists() async throws -> Bool {
        try await inner.auditTableExists()
    }

    /// Forward the database fact unchanged; the armed fault affects row queries only.
    public func hasNoTables() async throws -> Bool {
        try await inner.hasNoTables()
    }

    public func databaseHasUserTables() async throws -> Bool {
        try await inner.databaseHasUserTables()
    }

    /// Forwarded: the armed fault is query-side only, so a ledger read is never
    /// faulted.
    public func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion {
        try await inner.schemaLedgerVersion(for: kitID)
    }

    public func close() async {
        await inner.close()
    }

    /// The block receives a `FaultingRowStore` over the inner transaction's
    /// own row store; blob and audit handles are the transaction's own.
    public func transaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        try await inner.transaction(isolation: isolation) { [cell, hold] txn in
            try await block(DecoratedTransaction(
                rowStore: FaultingRowStore(wrapping: txn.rowStore, cell: cell, hold: hold), base: txn))
        }
    }

    public func currentSchemaVersion() async throws -> Int {
        try await inner.currentSchemaVersion()
    }

    public func currentSchemaVersion(for kitID: String) async throws -> Int {
        try await inner.currentSchemaVersion(for: kitID)
    }

    public func renameSchemaKit(
        from oldKitID: String,
        to newKitID: String
    ) async throws -> SchemaKitRenameOutcome {
        try await inner.renameSchemaKit(from: oldKitID, to: newKitID)
    }

    public func migrate(to schema: SchemaDeclaration) async throws {
        try await inner.migrate(to: schema)
    }

    public func withIndicesDropped<T: Sendable>(
        _ names: [String], _ body: @Sendable () async throws -> T
    ) async throws -> T {
        try await inner.withIndicesDropped(names, body)
    }

    public func withBulkWrites<T: Sendable>(
        _ body: @Sendable () async throws -> T
    ) async throws -> T {
        try await inner.withBulkWrites(body)
    }

    public func withBulkWrites<T: Sendable>(
        options: BulkWriteOptions,
        _ body: @Sendable () async throws -> T
    ) async throws -> T {
        try await inner.withBulkWrites(options: options, body)
    }

    public func withDeferredCheckpoints<T: Sendable>(
        walPages: Int, _ body: @Sendable () async throws -> T
    ) async throws -> T {
        try await inner.withDeferredCheckpoints(walPages: walPages, body)
    }

    public func checkpointWAL(mode: WalCheckpointMode) async throws -> WalCheckpointResult {
        try await inner.checkpointWAL(mode: mode)
    }
}
