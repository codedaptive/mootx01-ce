// RacingStorage.swift
//
// The racing storage that TunnelExpungeFollowupsTests, OperationalBitmapRaceTests and
// TombstoneCeilingTests share: a peer's drawer write that commits as a transaction opens.

import Foundation
import Testing
import PersistenceKit
import SubstrateTypes
@testable import LocusKit

/// A storage that applies one pending drawer write the next time a
/// transaction opens, then runs the transaction on the base storage: a peer's
/// write that commits as the transaction begins.
final class RacingStorage: Storage, @unchecked Sendable {
    let base: any Storage
    private let lock = NSLock()
    private var pending: (id: String, values: [String: TypedValue])?

    init(base: any Storage) { self.base = base }

    func stage(id: String, values: [String: TypedValue]) {
        lock.lock(); defer { lock.unlock() }
        pending = (id, values)
    }

    var applied: Bool {
        lock.lock(); defer { lock.unlock() }
        return pending == nil
    }

    private func take() -> (id: String, values: [String: TypedValue])? {
        lock.lock(); defer { lock.unlock() }
        let race = pending
        pending = nil
        return race
    }

    var configuration: EstateConfiguration { base.configuration }
    var rowStore: any RowStore { base.rowStore }
    var blobStore: any BlobStore { base.blobStore }
    var auditLog: any AuditLog { base.auditLog }
    var observer: any StorageObserver { base.observer }
    var datasetStore: any DatasetStore { get throws { try base.datasetStore } }
    func open(schema: SchemaDeclaration) async throws { try await base.open(schema: schema) }
    func openExisting(schema: SchemaDeclaration) async throws { try await base.openExisting(schema: schema) }
    func openExistingForUpgrade(schema: SchemaDeclaration) async throws { try await base.openExistingForUpgrade(schema: schema) }
    func databaseHasUserTables() async throws -> Bool { try await base.databaseHasUserTables() }
    func hasNoTables() async throws -> Bool { try await base.hasNoTables() }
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
        if let race = take() {
            _ = try await base.rowStore.update(
                table: "drawers", values: race.values,
                where: .eq(Column(table: "drawers", name: "id"), .text(race.id)))
        }
        return try await base.transaction(isolation: isolation, block)
    }
}
