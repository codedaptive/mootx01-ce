import Foundation
import PersistenceKit
import SubstrateTypes

extension CorpusInboundSyncStorage {
    /// Forwarded.
    public func open(schema: SchemaDeclaration) async throws {
        try await base.open(schema: schema)
    }

    /// Forwarded: the protocol default would refuse a read-only open the
    /// wrapped storage supports.
    public func openExisting(schema: SchemaDeclaration) async throws {
        try await base.openExisting(schema: schema)
    }

    /// Forwarded: the protocol default would refuse a catalog lookup the
    /// wrapped storage supports.
    public func tableExists(_ name: String) async throws -> Bool {
        try await base.tableExists(name)
    }

    /// Forwarded: the protocol default throws `featureGated`, which would hide
    /// the wrapped storage's no-tables fact (S-243); a catalog fact is not an inbound row.
    public func hasNoTables() async throws -> Bool {
        try await base.hasNoTables()
    }

    public func schemaLadderBase() -> SchemaLadderBase? { base.schemaLadderBase() }

    /// Forwarded.
    public func close() async { await base.close() }

    /// The block's row store applies the inbound rules over the transaction's
    /// own row store (PERSISTENCEKIT_SPEC B-2a), so an inbound write made
    /// inside a block lands on the transaction's connection. Blob and audit
    /// handles are the transaction's own.
    public func transaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        let storage = base
        return try await base.transaction(isolation: isolation) { txn in
            try await block(CorpusInboundTransaction(
                rowStore: CorpusInboundRowStore(base: txn.rowStore, owner: nil, storage: storage, transaction: txn),
                blobStore: txn.blobStore,
                auditLog: txn.auditLog))
        }
    }

    /// Forwarded so the wrapped storage's checkpoint policy is the one suspended.
    public func withBulkWrites<T: Sendable>(
        _ body: @Sendable () async throws -> T
    ) async throws -> T {
        try await base.withBulkWrites(body)
    }

    /// Forwarded: the protocol default ignores `options`; forwarding hands
    /// them to the wrapped storage's own bracket.
    public func withBulkWrites<T: Sendable>(
        options: BulkWriteOptions, _ body: @Sendable () async throws -> T
    ) async throws -> T {
        try await base.withBulkWrites(options: options, body)
    }

    /// Forwarded: the protocol default runs the body and drops no index, so the
    /// wrapped storage's window would never open.
    public func withIndicesDropped<T: Sendable>(
        _ names: [String], _ body: @Sendable () async throws -> T
    ) async throws -> T {
        try await base.withIndicesDropped(names, body)
    }

    /// Forwarded: the protocol default throws `featureGated`, which would hide
    /// the wrapped storage's answer.
    public func auditTableExists() async throws -> Bool {
        try await base.auditTableExists()
    }

    /// Forwarded so the wrapped storage's checkpoint threshold is the one deferred.
    public func withDeferredCheckpoints<T: Sendable>(
        walPages: Int, _ body: @Sendable () async throws -> T
    ) async throws -> T {
        try await base.withDeferredCheckpoints(walPages: walPages, body)
    }

    /// Forwarded: the protocol default answers `noWAL`, which would hide the
    /// wrapped storage's checkpoint.
    public func checkpointWAL(mode: WalCheckpointMode) async throws -> WalCheckpointResult {
        try await base.checkpointWAL(mode: mode)
    }

    /// Forwarded.
    public func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        try await base.captureInventorySnapshot(limits: limits)
    }

    /// Forwarded.
    public func currentSchemaVersion() async throws -> Int {
        try await base.currentSchemaVersion()
    }

    /// Forwarded.
    public func currentSchemaVersion(for kitID: String) async throws -> Int {
        try await base.currentSchemaVersion(for: kitID)
    }

    /// Forwarded: the protocol default would refuse a ledger probe the
    /// wrapped storage supports.
    public func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion {
        try await base.schemaLedgerVersion(for: kitID)
    }

    /// Forwarded.
    public func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await base.renameSchemaKit(from: oldKitID, to: newKitID)
    }

    /// Forwarded.
    public func migrate(to schema: SchemaDeclaration) async throws {
        try await base.migrate(to: schema)
    }
}
