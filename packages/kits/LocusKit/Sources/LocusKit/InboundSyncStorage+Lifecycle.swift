// InboundSyncStorage+Lifecycle.swift
//
// The `Storage` lifecycle, schema and bracket calls, forwarded to `base`
// unchanged: none of them carries an inbound row.

import Foundation
import MootProductIdentity
import OSLog
import PersistenceKit
import SubstrateTypes

extension InboundSyncStorage {

    public func open(schema: SchemaDeclaration) async throws {
        try await base.open(schema: schema)
    }

    /// Forwarded: the protocol default refuses a read-only open with
    /// `featureGated`, which would hide the base's own support for it.
    public func openExisting(schema: SchemaDeclaration) async throws {
        try await base.openExisting(schema: schema)
    }

    /// Forwarded: the protocol default throws `featureGated`, which would hide
    /// the base's own answer from a caller holding the seam.
    public func tableExists(_ name: String) async throws -> Bool {
        try await base.tableExists(name)
    }

    /// Forwards the base's catalog fact unchanged (LOCUSKIT_SPEC
    /// § INBOUND_DEVICE_LOCAL_BITS, Local operations): a catalog fact is not an
    /// inbound row, so the inbound rules do not apply.
    public func hasNoTables() async throws -> Bool {
        try await base.hasNoTables()
    }

    /// Forwarded: the protocol default throws `featureGated`, which would hide
    /// the base's own schema ledger (absent, or the kit's version) from a
    /// caller holding the seam.
    public func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion {
        try await base.schemaLedgerVersion(for: kitID)
    }

    public func close() async { await base.close() }

    /// Forwarded so the base's checkpoint policy is the one suspended: a bulk
    /// write is a local bracket, not an inbound row, and the protocol default
    /// would run `body` without it.
    public func withBulkWrites<T: Sendable>(
        _ body: @Sendable () async throws -> T
    ) async throws -> T {
        try await base.withBulkWrites(body)
    }

    /// Forwarded so the base's bulk-write options (`relaxesDurability`) are the
    /// ones applied; the protocol default would drop them and run the plain
    /// bracket. A local bracket, not an inbound row: R-7, S-3 and the
    /// device-local bits do not apply.
    public func withBulkWrites<T: Sendable>(
        options: BulkWriteOptions, _ body: @Sendable () async throws -> T
    ) async throws -> T {
        try await base.withBulkWrites(options: options, body)
    }

    /// Forwarded so the base's checkpoint threshold is the one deferred; the
    /// protocol default would run `body` without it.
    public func withDeferredCheckpoints<T: Sendable>(
        walPages: Int, _ body: @Sendable () async throws -> T
    ) async throws -> T {
        try await base.withDeferredCheckpoints(walPages: walPages, body)
    }

    /// Forwarded so the base's write-ahead log is the one checkpointed and its
    /// row is the answer; the protocol default answers `WalCheckpointResult.noWAL`,
    /// which would hide the base's own answer. A checkpoint acts on this device's
    /// own storage, not an inbound row, so the inbound rules do not apply.
    public func checkpointWAL(mode: WalCheckpointMode) async throws -> WalCheckpointResult {
        try await base.checkpointWAL(mode: mode)
    }

    /// Forwarded so the base's index-drop window is the one `body` runs in;
    /// the protocol default would run `body` with the indices still in place.
    /// A local operation, not an inbound row: R-7, S-3 and the device-local
    /// bits do not apply.
    public func withIndicesDropped<T: Sendable>(
        _ names: [String], _ body: @Sendable () async throws -> T
    ) async throws -> T {
        try await base.withIndicesDropped(names, body)
    }

    /// Forwarded so the base's answer is the one reported; the protocol
    /// default would throw `featureGated` and hide it. A local read, not an
    /// inbound row: R-7, S-3 and the device-local bits do not apply.
    public func auditTableExists() async throws -> Bool {
        try await base.auditTableExists()
    }

    /// Forwarded so the base's answer is the one reported: a plaintext file
    /// opened beside a configured key or a key at the install key path is "encryption pending" (ruling R-40), and
    /// the protocol default would hide that behind `false`.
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
