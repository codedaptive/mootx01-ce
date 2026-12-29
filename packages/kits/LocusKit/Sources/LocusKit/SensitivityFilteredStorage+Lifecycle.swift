// SensitivityFilteredStorage+Lifecycle.swift
//
// The `Storage` lifecycle, schema and bracket calls, forwarded to `base`;
// a transaction's row store is the ceiling filter over the transaction's own.

import Foundation
import os
import MootProductIdentity
import PersistenceKit
import SubstrateTypes

extension SensitivityFilteredStorage {

    // MARK: Forwarded lifecycle and schema

    public func open(schema: SchemaDeclaration) async throws {
        try await base.open(schema: schema)
    }

    /// Forwarded through the seam to the base: the protocol default refuses a
    /// read-only open with `featureGated`, which would hide the base's own
    /// support for it.
    public func openExisting(schema: SchemaDeclaration) async throws {
        try await base.openExisting(schema: schema)
    }

    /// Forwarded through the seam to the base: the protocol default throws
    /// `featureGated`, which would hide the base's own answer. A catalog
    /// question about a table, not a row, so the ceiling does not apply.
    public func tableExists(_ name: String) async throws -> Bool {
        try await base.tableExists(name)
    }

    /// Forwards the base's catalog fact unchanged through the inbound seam
    /// (LOCUSKIT_SPEC § INBOUND_DEVICE_LOCAL_BITS, Local operations): a catalog
    /// fact is not an inbound row, so neither the inbound rules nor the ceiling apply.
    public func hasNoTables() async throws -> Bool {
        try await base.hasNoTables()
    }

    /// Forwarded through the seam to the base: the protocol default throws
    /// `featureGated`, which would hide the base's own schema ledger (absent,
    /// or the kit's version). A catalog and ledger question, not a row, so the
    /// ceiling does not apply.
    public func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion {
        try await base.schemaLedgerVersion(for: kitID)
    }

    public func close() async { await base.close() }

    /// The block's row store is the filter over the transaction's own row
    /// store (PERSISTENCEKIT_SPEC B-2a), which `InboundSyncStorage`'s block
    /// provides: an inbound sync write made inside a block passes the same
    /// ceiling gate and inbound rules as one made through `rowStore`, and is
    /// written on the transaction's connection. Blob and audit handles are
    /// the transaction's own, as `blobStore` and `auditLog` forward unchanged.
    public func transaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        try await base.transaction(isolation: isolation) { [self] txn in
            try await block(SensitivityFilteredTransaction(
                rowStore: SensitivityFilteredRowStore(
                    base: txn.rowStore,
                    ceilingGetter: { [self] in self.syncCeiling }),
                blobStore: txn.blobStore,
                auditLog: txn.auditLog))
        }
    }

    /// Forwarded so the wrapped backend's checkpoint policy is the one
    /// suspended; the protocol default would silently skip the bracket.
    public func withBulkWrites<T: Sendable>(
        _ body: @Sendable () async throws -> T
    ) async throws -> T {
        try await base.withBulkWrites(body)
    }

    /// Forwarded through the seam so the wrapped backend's bulk-write options
    /// (`relaxesDurability`) are the ones applied; the protocol default would
    /// drop them and run the plain bracket. A local bracket, not an inbound
    /// row: R-7, S-3, the device-local bits and the ceiling do not apply.
    public func withBulkWrites<T: Sendable>(
        options: BulkWriteOptions, _ body: @Sendable () async throws -> T
    ) async throws -> T {
        try await base.withBulkWrites(options: options, body)
    }

    /// Forwarded so the wrapped backend's checkpoint threshold is the one
    /// deferred; the protocol default would silently skip the bracket.
    public func withDeferredCheckpoints<T: Sendable>(
        walPages: Int, _ body: @Sendable () async throws -> T
    ) async throws -> T {
        try await base.withDeferredCheckpoints(walPages: walPages, body)
    }

    /// Forwarded through the seam: `base` is the `InboundSyncStorage` over the
    /// real storage, which forwards on, so the wrapped backend's checkpoint row
    /// is the answer; the protocol default answers `WalCheckpointResult.noWAL`
    /// and would hide it. A local operation, not an inbound row: R-7, S-3, the
    /// device-local bits and the ceiling do not apply.
    public func checkpointWAL(mode: WalCheckpointMode) async throws -> WalCheckpointResult {
        try await base.checkpointWAL(mode: mode)
    }

    /// Forwarded through the seam: `base` is the `InboundSyncStorage` over the
    /// real storage, which forwards on, so the wrapped backend's index-drop
    /// window is the one `body` runs in; the protocol default would run `body`
    /// with the indices still in place. A local operation, not an inbound
    /// row: R-7, S-3, the device-local bits and the ceiling do not apply.
    public func withIndicesDropped<T: Sendable>(
        _ names: [String], _ body: @Sendable () async throws -> T
    ) async throws -> T {
        try await base.withIndicesDropped(names, body)
    }

    /// Forwarded through the seam so the wrapped backend's answer is the one
    /// reported; the protocol default would throw `featureGated` and hide it.
    /// A local read, not an inbound row: R-7, S-3, the device-local bits and
    /// the ceiling do not apply.
    public func auditTableExists() async throws -> Bool {
        try await base.auditTableExists()
    }

    /// Forwarded through the seam: `base` is the `InboundSyncStorage` over the
    /// real storage, which forwards the answer from there. The protocol default
    /// would hide a pending encryption (ruling R-40) behind `false`.
    public var encryptionPending: Bool { base.encryptionPending }

    public func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        try await base.captureInventorySnapshot(limits: limits)
    }

    public func currentSchemaVersion() async throws -> Int {
        try await base.currentSchemaVersion()
    }

    public func currentSchemaVersion(for kitID: String) async throws -> Int {
        try await base.currentSchemaVersion(for: kitID)
    }

    public func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await base.renameSchemaKit(from: oldKitID, to: newKitID)
    }

    public func migrate(to schema: SchemaDeclaration) async throws {
        try await base.migrate(to: schema)
    }
}
