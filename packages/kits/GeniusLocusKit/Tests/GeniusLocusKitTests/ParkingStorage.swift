// ParkingStorage.swift
// ParkingStorage: a Storage wrapper whose audit-log reads pass through a RefreshGate.

import Testing
import Foundation
import EngramLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit
@testable import SynapseKit

/// Forwards every `AuditLog` call to `inner`. `iterate` first passes through the gate.
fileprivate struct ParkingAuditLog: AuditLog {
    let inner: any AuditLog
    let gate: RefreshGate

    func append(_ event: AuditEvent) async throws { try await inner.append(event) }

    func appendBatch(_ events: [AuditEvent]) async throws { try await inner.appendBatch(events) }

    func iterate(after: HLC?, rowID: UUID?, limit: Int) async throws -> [AuditEvent] {
        await gate.parkIfArmed()
        return try await inner.iterate(after: after, rowID: rowID, limit: limit)
    }

    func eventsForRow(_ rowID: UUID) async throws -> [AuditEvent] { try await inner.eventsForRow(rowID) }

    func count() async throws -> Int { try await inner.count() }
}

/// Forwards every `Storage` requirement to `inner`. Its audit log parks through `gate`.
/// Every requirement is forwarded, so no call falls through to a protocol default.
final class ParkingStorage: Storage, @unchecked Sendable {
    private let inner: any Storage
    private let gate: RefreshGate

    init(wrapping inner: any Storage, gate: RefreshGate) {
        self.inner = inner
        self.gate = gate
    }

    var configuration: EstateConfiguration { inner.configuration }
    var encryptionPending: Bool { inner.encryptionPending }
    var rowStore: any RowStore { inner.rowStore }
    var blobStore: any BlobStore { inner.blobStore }
    var auditLog: any AuditLog { ParkingAuditLog(inner: inner.auditLog, gate: gate) }
    var observer: any StorageObserver { inner.observer }
    var datasetStore: any DatasetStore { get throws { try inner.datasetStore } }

    func open(schema: SchemaDeclaration) async throws { try await inner.open(schema: schema) }

    func openExisting(schema: SchemaDeclaration) async throws { try await inner.openExisting(schema: schema) }
    func tableExists(_ name: String) async throws -> Bool { try await inner.tableExists(name) }
    func hasNoTables() async throws -> Bool { try await inner.hasNoTables() }
    func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion { try await inner.schemaLedgerVersion(for: kitID) }

    func close() async { await inner.close() }

    func transaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        try await inner.transaction(isolation: isolation, block)
    }

    func withBulkWrites<T: Sendable>(_ body: @Sendable () async throws -> T) async throws -> T {
        try await inner.withBulkWrites(body)
    }

    func withDeferredCheckpoints<T: Sendable>(
        walPages: Int, _ body: @Sendable () async throws -> T
    ) async throws -> T {
        try await inner.withDeferredCheckpoints(walPages: walPages, body)
    }

    func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        try await inner.captureInventorySnapshot(limits: limits)
    }

    func currentSchemaVersion() async throws -> Int { try await inner.currentSchemaVersion() }

    func currentSchemaVersion(for kitID: String) async throws -> Int {
        try await inner.currentSchemaVersion(for: kitID)
    }

    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await inner.renameSchemaKit(from: oldKitID, to: newKitID)
    }

    func migrate(to schema: SchemaDeclaration) async throws { try await inner.migrate(to: schema) }
}
