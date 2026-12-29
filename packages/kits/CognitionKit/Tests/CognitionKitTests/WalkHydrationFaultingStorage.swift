// WalkHydrationFaultingStorage.swift
//
// The storage DeclaredReadRefusalTests opens GLK on to fault the walk-only
// hydration read.

import Foundation
import PersistenceKit

// MARK: - Faulting storage

/// A forwarding `Storage` whose row stores, the transaction's included, query
/// through a `WalkHydrationFault`.
final class WalkHydrationFaultingStorage: Storage, @unchecked Sendable {
    private let inner: any Storage
    private let fault: WalkHydrationFault

    /// Wrap an opened `inner` backend with `fault`.
    init(wrapping inner: any Storage, fault: WalkHydrationFault) {
        self.inner = inner
        self.fault = fault
    }

    var configuration: EstateConfiguration { inner.configuration }
    var encryptionPending: Bool { inner.encryptionPending }
    var rowStore: any RowStore { WalkHydrationFaultRowStore(wrapping: inner.rowStore, fault: fault) }
    var blobStore: any BlobStore { inner.blobStore }
    var auditLog: any AuditLog { inner.auditLog }
    var observer: any StorageObserver { inner.observer }

    func open(schema: SchemaDeclaration) async throws { try await inner.open(schema: schema) }
    func openExisting(schema: SchemaDeclaration) async throws {
        try await inner.openExisting(schema: schema)
    }
    func close() async { await inner.close() }

    func transaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        try await inner.transaction(isolation: isolation) { [fault] txn in
            try await block(WalkHydrationFaultTransaction(
                rowStore: WalkHydrationFaultRowStore(wrapping: txn.rowStore, fault: fault),
                base: txn))
        }
    }

    func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        try await inner.captureInventorySnapshot(limits: limits)
    }

    func currentSchemaVersion() async throws -> Int { try await inner.currentSchemaVersion() }

    func currentSchemaVersion(for kitID: String) async throws -> Int {
        try await inner.currentSchemaVersion(for: kitID)
    }

    func renameSchemaKit(
        from oldKitID: String, to newKitID: String
    ) async throws -> SchemaKitRenameOutcome {
        try await inner.renameSchemaKit(from: oldKitID, to: newKitID)
    }

    func migrate(to schema: SchemaDeclaration) async throws { try await inner.migrate(to: schema) }
}
