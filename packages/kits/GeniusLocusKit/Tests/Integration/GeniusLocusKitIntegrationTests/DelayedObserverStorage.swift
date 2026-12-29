// DelayedObserverStorage.swift
//
// Test-only fault injection for the P14 suite. The observer parks every change
// except derivation_results on a gate the test releases. The artifact wait first
// observes the result's outbox entry, then releases the held notifications, so
// the remaining artifact entries must arrive after the result without a timed hold.
// The gate signals each park to its subscribers, so the wait wakes to release it.

import Foundation
import PersistenceKit

/// A `Storage` that forwards every member to `base`, with a delayed observer.
///
/// The wrapper must sit on the RAW storage, beneath `SensitivityFilteredStorage`
/// and `DerivationSyncStorage`: `DerivationSyncStorage` casts its base to
/// `SensitivityFilteredStorage` to read the sync ceiling, so a wrapper placed
/// between those two layers would break the cast.
struct DelayedObserverStorage: Storage {
    let base: any Storage
    /// The test-owned gate controlling change delivery.
    let gate: ObserverDeliveryGate

    /// Holds non-result notifications until the test releases them.
    init(wrapping base: any Storage, gate: ObserverDeliveryGate) {
        self.base = base
        self.gate = gate
    }

    var configuration: EstateConfiguration { base.configuration }
    var rowStore: any RowStore { base.rowStore }
    var blobStore: any BlobStore { base.blobStore }
    var auditLog: any AuditLog { base.auditLog }
    var observer: any StorageObserver { DelayedObserver(base: base.observer, gate: gate) }
    var datasetStore: any DatasetStore { get throws { try base.datasetStore } }
    /// Forwarded, not a constant: the base answers for its own file.
    var encryptionPending: Bool { base.encryptionPending }

    func open(schema: SchemaDeclaration) async throws { try await base.open(schema: schema) }
    func openExisting(schema: SchemaDeclaration) async throws { try await base.openExisting(schema: schema) }
    func tableExists(_ name: String) async throws -> Bool { try await base.tableExists(name) }
    func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion { try await base.schemaLedgerVersion(for: kitID) }
    func hasNoTables() async throws -> Bool { try await base.hasNoTables() }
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

/// Parks notifications until the test releases them, except result rows, which pass through.
private struct DelayedObserver: StorageObserver {
    let base: any StorageObserver
    let gate: ObserverDeliveryGate

    func observe(table: String, events: Set<StorageEvent>) -> AsyncStream<TableChange> {
        // Subscribe to the base here, not inside the stream's build closure, so the
        // subscription exists before this call returns and no change is missed.
        let changes = base.observe(table: table, events: events)
        guard table != "derivation_results" else { return changes }
        return AsyncStream { continuation in
            // Each stream stays sequential while the test controls when its next
            // notification may proceed. Cancellation must not deliver a parked change.
            let forwarder = Task {
                for await change in changes {
                    await gate.wait()
                    guard !Task.isCancelled else { break }
                    continuation.yield(change)
                }
                continuation.finish()
            }
            continuation.onTermination = { _ in forwarder.cancel() }
        }
    }

    func observeBlobs() -> AsyncStream<BlobChange> { base.observeBlobs() }
    func observeDirtyChain() -> AsyncStream<DirtyChainEvent> { base.observeDirtyChain() }
}
