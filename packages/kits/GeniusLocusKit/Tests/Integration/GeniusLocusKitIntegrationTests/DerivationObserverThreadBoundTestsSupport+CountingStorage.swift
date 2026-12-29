import Foundation
import Testing
@testable import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory

// DerivationObserverThreadBoundTests support: the Storage wrapper that forwards every member to its
// base and counts the table subscriptions its observer hands out.

/// A `Storage` that forwards every member to `base`, and counts the table subscriptions its observer
/// hands out. It sits on the RAW storage, beneath `DerivationSyncStorage`, for the reason given in
/// `DelayedObserverStorage`.
struct SubscriptionCountingStorage: Storage {
    let base: any Storage
    let live: LiveSubscriptionSet

    init(wrapping base: any Storage, live: LiveSubscriptionSet) {
        self.base = base
        self.live = live
    }

    var configuration: EstateConfiguration { base.configuration }
    var rowStore: any RowStore { base.rowStore }
    var blobStore: any BlobStore { base.blobStore }
    var auditLog: any AuditLog { base.auditLog }
    var observer: any StorageObserver { SubscriptionCountingObserver(base: base.observer, live: live) }
    var datasetStore: any DatasetStore { get throws { try base.datasetStore } }
    var encryptionPending: Bool { base.encryptionPending }

    func open(schema: SchemaDeclaration) async throws { try await base.open(schema: schema) }
    func openExisting(schema: SchemaDeclaration) async throws { try await base.openExisting(schema: schema) }
    func tableExists(_ name: String) async throws -> Bool { try await base.tableExists(name) }
    func hasNoTables() async throws -> Bool { try await base.hasNoTables() }
    func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion { try await base.schemaLedgerVersion(for: kitID) }
    func close() async { await base.close() }
    func transaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        try await base.transaction(isolation: isolation, block)
    }
    func withBulkWrites<T: Sendable>(_ body: @Sendable () async throws -> T) async throws -> T {
        try await base.withBulkWrites(body)
    }
    func withDeferredCheckpoints<T: Sendable>(
        walPages: Int, _ body: @Sendable () async throws -> T
    ) async throws -> T {
        try await base.withDeferredCheckpoints(walPages: walPages, body)
    }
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
}

/// Counts each table subscription from the moment it is handed out until its stream terminates.
/// Termination cancels the forwarder, which ends the base stream beneath it and so releases the
/// base subscription. Blob and dirty-chain streams are forwarded uncounted: the derived observer
/// does not open them on the path this guard measures.
private struct SubscriptionCountingObserver: StorageObserver {
    let base: any StorageObserver
    let live: LiveSubscriptionSet

    func observe(table: String, events: Set<StorageEvent>) -> AsyncStream<TableChange> {
        // Subscribe to the base here, not inside the stream's build closure, so the base
        // subscription exists before this call returns and no change is missed.
        let changes = base.observe(table: table, events: events)
        let id = UUID()
        live.open(id)
        return AsyncStream { continuation in
            let forwarder = Task {
                for await change in changes { continuation.yield(change) }
                continuation.finish()
            }
            continuation.onTermination = { _ in
                forwarder.cancel()
                live.close(id)
            }
        }
    }

    func observeBlobs() -> AsyncStream<BlobChange> { base.observeBlobs() }
    func observeDirtyChain() -> AsyncStream<DirtyChainEvent> { base.observeDirtyChain() }
}
