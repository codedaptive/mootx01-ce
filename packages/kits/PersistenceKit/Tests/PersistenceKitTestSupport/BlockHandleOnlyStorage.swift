// BlockHandleOnlyStorage.swift
//
// Test-support: a forwarding Storage that refuses a write made through its
// OUTER row and blob handles (`rowStore`, `blobStore`) while one of its own
// transaction blocks is open. The block's handles are the inner transaction's,
// unchanged.
//
// A kit whose block writes through `storage.rowStore` instead of the block's
// `txn.rowStore` fails under this wrapper. That write is in the transaction
// on SQLite only, by sharing the connection. On PostgreSQL it runs on another
// pooled connection, outside the transaction (PERSISTENCEKIT_SPEC B-2a).
// Wrap a SQLite or InMemory storage in it to prove a block writes through its
// own handle without a PostgreSQL server.
//
// Reads through the outer handles are forwarded at all times. Writes outside
// any block are forwarded too, so setup and the kit's single-statement writes
// behave as on the inner storage.

import Foundation
import PersistenceKit

/// See the file header.
public final class BlockHandleOnlyStorage: Storage, @unchecked Sendable {

    private let inner: any Storage
    private let lock = NSLock()
    private var openBlocks = 0

    /// Wrap `inner`, which must already be opened or be opened through this
    /// wrapper.
    public init(wrapping inner: any Storage) {
        self.inner = inner
    }

    /// True while a transaction block opened through this wrapper is running.
    var blockOpen: Bool { lock.withLock { openBlocks > 0 } }

    func refuseInsideBlock(_ target: String) throws {
        if blockOpen { throw OuterHandleWriteInsideBlock(target: target) }
    }

    // MARK: Storage

    public var configuration: EstateConfiguration { inner.configuration }
    public var encryptionPending: Bool { inner.encryptionPending }
    public var rowStore: any RowStore { OuterRows(inner: inner.rowStore, owner: self) }
    public var blobStore: any BlobStore { OuterBlobs(inner: inner.blobStore, owner: self) }
    /// Forwarded unchecked: none of the kit blocks this wrapper is used for
    /// writes the audit log, so audit writes are not refused.
    public var auditLog: any AuditLog { inner.auditLog }
    public var observer: any StorageObserver { inner.observer }
    public var datasetStore: any DatasetStore { get throws { try inner.datasetStore } }

    public func open(schema: SchemaDeclaration) async throws { try await inner.open(schema: schema) }

    public func schemaLadderBase() -> SchemaLadderBase? { inner.schemaLadderBase() }
    /// Forward read-only registration; it requires no transaction write handle.
    public func openExisting(schema: SchemaDeclaration) async throws { try await inner.openExisting(schema: schema) }
    public func openExistingForUpgrade(schema: SchemaDeclaration) async throws { try await inner.openExistingForUpgrade(schema: schema) }
    /// Forward catalog checks unchanged, including while a transaction is open.
    public func tableExists(_ name: String) async throws -> Bool { try await inner.tableExists(name) }
    /// Forward the audit-table catalog check unchanged, as `tableExists`.
    public func auditTableExists() async throws -> Bool { try await inner.auditTableExists() }
    /// Forward the database fact unchanged; it needs no transaction write handle.
    public func hasNoTables() async throws -> Bool { try await inner.hasNoTables() }
    public func databaseHasUserTables() async throws -> Bool { try await inner.databaseHasUserTables() }
    /// Forward the ledger read unchanged; it writes nothing.
    public func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion {
        try await inner.schemaLedgerVersion(for: kitID)
    }
    public func close() async { await inner.close() }

    /// The block receives the inner transaction's own handles, unchanged.
    public func transaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        lock.withLock { openBlocks += 1 }
        defer { lock.withLock { openBlocks -= 1 } }
        return try await inner.transaction(isolation: isolation, block)
    }

    public func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        try await inner.captureInventorySnapshot(limits: limits)
    }
    public func currentSchemaVersion() async throws -> Int { try await inner.currentSchemaVersion() }
    public func currentSchemaVersion(for kitID: String) async throws -> Int {
        try await inner.currentSchemaVersion(for: kitID)
    }
    public func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await inner.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    public func migrate(to schema: SchemaDeclaration) async throws { try await inner.migrate(to: schema) }
    public func withIndicesDropped<T: Sendable>(
        _ names: [String], _ body: @Sendable () async throws -> T
    ) async throws -> T {
        try await inner.withIndicesDropped(names, body)
    }
}
