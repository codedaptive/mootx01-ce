import ConvergenceKit
import Foundation
import LocusKit
import MootProductIdentity
import PersistenceKit
import os

extension DerivationSyncStorage {
    public var configuration: EstateConfiguration { base.configuration }
    /// Forwarded so an estate opened plaintext beside its key still reports
    /// "encryption pending" through this wrapper (PersistenceKit ruling R-40);
    /// the protocol default answers false.
    public var encryptionPending: Bool { base.encryptionPending }
    public var rowStore: any RowStore { DerivedRowStore(base: base.rowStore, owner: self) }
    public var blobStore: any BlobStore { base.blobStore }
    public var auditLog: any AuditLog { base.auditLog }
    public var datasetStore: any DatasetStore { get throws { try base.datasetStore } }
    public var observer: any StorageObserver { DerivedObserver(base: base.observer, owner: self) }
    public func open(schema: SchemaDeclaration) async throws { try await base.open(schema: schema) }
    public func openExisting(schema: SchemaDeclaration) async throws { try await base.openExisting(schema: schema) }
    public func openExistingForUpgrade(schema: SchemaDeclaration) async throws {
        try await base.openExistingForUpgrade(schema: schema)
    }
    public func tableExists(_ name: String) async throws -> Bool { try await base.tableExists(name) }
    public func databaseHasUserTables() async throws -> Bool { try await base.databaseHasUserTables() }
    public func hasNoTables() async throws -> Bool { try await base.hasNoTables() }
    /// Forwarded so the answer is the base's ledger read (`.absent` or
    /// `.version(n)`); the protocol default throws
    /// `featureGated("schemaLedgerVersion")`.
    public func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion {
        try await base.schemaLedgerVersion(for: kitID)
    }
    public func close() async { await base.close() }
    public func transaction<T: Sendable>(isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T) async throws -> T {
        try await base.transaction(isolation: isolation) { transaction in
            try await block(DerivedTransaction(base: transaction, owner: self))
        }
    }
    /// Forwarded so the wrapped backend's checkpoint policy is the one
    /// suspended; the protocol default would silently skip the bracket.
    public func withBulkWrites<T: Sendable>(
        _ body: @Sendable () async throws -> T
    ) async throws -> T {
        try await base.withBulkWrites(body)
    }

    /// Forwarded so the wrapped backend's checkpoint threshold is the one
    /// deferred; the protocol default would silently skip the bracket.
    public func withDeferredCheckpoints<T: Sendable>(
        walPages: Int, _ body: @Sendable () async throws -> T
    ) async throws -> T {
        try await base.withDeferredCheckpoints(walPages: walPages, body)
    }

    public func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        try await base.captureInventorySnapshot(limits: limits)
    }
    public func currentSchemaVersion() async throws -> Int { try await base.currentSchemaVersion() }
    public func currentSchemaVersion(for kitID: String) async throws -> Int { try await base.currentSchemaVersion(for: kitID) }
    public func renameSchemaKit(from old: String, to new: String) async throws -> SchemaKitRenameOutcome {
        try await base.renameSchemaKit(from: old, to: new)
    }
    public func migrate(to schema: SchemaDeclaration) async throws { try await base.migrate(to: schema) }
}
