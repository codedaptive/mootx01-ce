import Foundation
import PersistenceKit

/// Relays each stream of `upstream` into a stream of its own. The relay records the
/// stream as observed when it opens, and as terminated when the consumer cancels it.
/// Its relay Task is cancelled with it, so the upstream subscription ends too.
private struct TallyingObserver: StorageObserver {
    let upstream: any StorageObserver
    let tally: StreamTally

    func observe(table: String, events: Set<StorageEvent>) -> AsyncStream<TableChange> {
        let source = upstream.observe(table: table, events: events)
        let (stream, continuation) = AsyncStream<TableChange>.makeStream()
        let relay = Task {
            for await change in source {
                continuation.yield(change)
            }
            continuation.finish()
        }
        let counter = tally
        counter.recordObserved()
        continuation.onTermination = { _ in
            relay.cancel()
            counter.recordTerminated()
        }
        return stream
    }

    func observeBlobs() -> AsyncStream<BlobChange> { upstream.observeBlobs() }

    func observeDirtyChain() -> AsyncStream<DirtyChainEvent> { upstream.observeDirtyChain() }
}

/// A storage that forwards everything to `base`, except that `observer` wraps the
/// base observer so every stream it opens is counted in `tally`.
final class ObserverTallyStorage: Storage, @unchecked Sendable {
    let base: any Storage
    let tally: StreamTally

    init(base: any Storage, tally: StreamTally) {
        self.base = base
        self.tally = tally
    }

    var configuration: EstateConfiguration { base.configuration }
    var rowStore: any RowStore { base.rowStore }
    var blobStore: any BlobStore { base.blobStore }
    var auditLog: any AuditLog { base.auditLog }
    var observer: any StorageObserver { TallyingObserver(upstream: base.observer, tally: tally) }
    var datasetStore: any DatasetStore { get throws { try base.datasetStore } }
    var encryptionPending: Bool { base.encryptionPending }
    func open(schema: SchemaDeclaration) async throws { try await base.open(schema: schema) }
    func openExisting(schema: SchemaDeclaration) async throws { try await base.openExisting(schema: schema) }
    func openExistingForUpgrade(schema: SchemaDeclaration) async throws { try await base.openExistingForUpgrade(schema: schema) }
    func close() async { await base.close() }
    func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        try await base.captureInventorySnapshot(limits: limits)
    }
    func currentSchemaVersion() async throws -> Int { try await base.currentSchemaVersion() }
    func currentSchemaVersion(for kitID: String) async throws -> Int { try await base.currentSchemaVersion(for: kitID) }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await base.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    func migrate(to schema: SchemaDeclaration) async throws { try await base.migrate(to: schema) }
    func tableExists(_ name: String) async throws -> Bool { try await base.tableExists(name) }
    func withBulkWrites<T: Sendable>(_ body: @Sendable () async throws -> T) async throws -> T {
        try await base.withBulkWrites(body)
    }
    func withDeferredCheckpoints<T: Sendable>(
        walPages: Int, _ body: @Sendable () async throws -> T
    ) async throws -> T {
        try await base.withDeferredCheckpoints(walPages: walPages, body)
    }
    func transaction<T: Sendable>(isolation: IsolationLevel,
                                  _ block: @Sendable (any StorageTransaction) async throws -> T) async throws -> T {
        try await base.transaction(isolation: isolation, block)
    }
}
