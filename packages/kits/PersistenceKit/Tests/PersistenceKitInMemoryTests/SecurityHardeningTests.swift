// SecurityHardeningTests.swift
//
// Security hardening tests (InMemory backend).
//
// InMemory transaction notification isolation: row and blob change events
//      must not be delivered to observers when the enclosing transaction is rolled
//      back. Prior to the fix, notifications were dispatched immediately inside
//      the transaction block, exposing phantom state to sync engines.
//
// InMemory blob hub isolation: same isolation guarantee for blob events.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
@testable import PersistenceKitInMemory

// MARK: - Shared helpers

private func makeStorage() -> InMemoryStorage {
    InMemoryStorage(configuration: EstateConfiguration(
        estateID: UUID(),
        backend: .inMemory
    ))
}

private func openSchema(_ storage: InMemoryStorage) async throws {
    try await storage.open(schema: SchemaDeclaration(
        kitID: "SecurityHardeningInMemoryTestKit",
        version: 1,
        tables: [
            TableDeclaration(
                name: "items",
                columns: [.uuid("id"), .text("label"), .bitmap("flags")],
                primaryKey: ["id"]
            )
        ]
    ))
}

@Suite("SecurityHardeningTests — InMemory notification isolation", .timeLimit(.minutes(1)))
struct InMemoryNotificationIsolationTests {

    // MARK: Row change isolation

    /// A row inserted inside a rolled-back transaction must not fire a row
    /// change notification. The observer must receive zero events.
    ///
    /// Registers the stream BEFORE the transaction, performs a rollback inside
    /// the transaction, then requires a subsequent committed marker to arrive first.
    @Test func rolledBackRowInsertDoesNotFireObserver() async throws {
        let storage = makeStorage()
        try await openSchema(storage)

        // Subscribe before the transaction so the stream is live.
        let stream = storage.observer.observe(table: "items", events: [.insert])


        struct ForcedRollback: Error {}
        do {
            try await storage.transaction { txn in
                _ = try await txn.rowStore.insert(
                    table: "items",
                    values: ["id": .uuid(UUID()), "label": .text("ghost"), "flags": .bitmap(0)]
                )
                throw ForcedRollback()
            }
        } catch is ForcedRollback {}

        let rows = try await storage.rowStore.query(table: "items")
        #expect(rows.isEmpty, "Rolled-back row must not be readable from storage")
        let marker = UUID()
        _ = try await storage.rowStore.insert(table: "items", values: [
            "id": .uuid(marker), "label": .text("marker"), "flags": .bitmap(0),
        ])
        let winner = await firstDelivered(stream)

        #expect(
            winner?.rowKey == marker,
            "Row observer received an event for a rolled-back transaction"
        )
    }

    /// A row inserted in a committed transaction MUST fire the observer.
    /// Confirms the buffering mechanism only suppresses rolled-back events.
    @Test func committedRowInsertFiresObserver() async throws {
        let storage = makeStorage()
        try await openSchema(storage)

        let stream = storage.observer.observe(table: "items", events: [.insert])

        let id = UUID()
        try await storage.transaction { txn in
            _ = try await txn.rowStore.insert(
                table: "items",
                values: ["id": .uuid(id), "label": .text("real"), "flags": .bitmap(0)]
            )
        }

        let change = await firstDelivered(stream)

        #expect(change != nil, "Committed insert must fire row observer")
        #expect(change?.event == .insert)
    }

    // MARK: Blob change isolation (InMemory blob hub)

    /// A blob written inside a rolled-back transaction must not be delivered
    /// to blob observers and must not be readable from storage.
    @Test func rolledBackBlobWriteDoesNotFireObserver() async throws {
        let storage = makeStorage()
        try await openSchema(storage)

        let blobStream = storage.observer.observeBlobs()

        let blobKey = "blob-notify/\(UUID().uuidString)"

        struct ForcedRollback: Error {}
        do {
            try await storage.transaction { txn in
                try await txn.blobStore.put(key: blobKey, bytes: Data([0xDE, 0xAD]))
                throw ForcedRollback()
            }
        } catch is ForcedRollback {}

        let marker = "marker-\(UUID().uuidString)"
        try await storage.blobStore.put(key: marker, bytes: Data())
        let change = await firstDelivered(blobStream)

        #expect(
            change?.key == marker,
            "Blob observer received an event for a rolled-back transaction"
        )

        let stored = try await storage.blobStore.get(key: blobKey)
        #expect(stored == nil, "Rolled-back blob must not be readable from storage")
    }

    /// A blob written in a committed transaction MUST fire the blob observer.
    @Test func committedBlobWriteFiresObserver() async throws {
        let storage = makeStorage()
        try await openSchema(storage)

        let blobStream = storage.observer.observeBlobs()

        let blobKey = "blob-notify/committed/\(UUID().uuidString)"
        try await storage.transaction { txn in
            try await txn.blobStore.put(key: blobKey, bytes: Data([0xAB, 0xCD]))
        }

        let change = await firstDelivered(blobStream)

        #expect(change != nil, "Committed blob put must fire blob observer")
        #expect(change?.key == blobKey)
        #expect(change?.event == .put)
    }

    /// A blob deleted inside a rolled-back transaction must not be delivered to
    /// blob observers, and the blob must still be readable after the rollback.
    @Test func rolledBackBlobDeleteDoesNotFireObserver() async throws {
        let storage = makeStorage()
        try await openSchema(storage)

        let blobKey = "blob-notify/delete/\(UUID().uuidString)"
        // Seed the blob outside any transaction, before subscribing.
        try await storage.blobStore.put(key: blobKey, bytes: Data([0xFF]))

        let blobStream = storage.observer.observeBlobs()

        struct ForcedRollback: Error {}
        do {
            try await storage.transaction { txn in
                try await txn.blobStore.delete(key: blobKey)
                throw ForcedRollback()
            }
        } catch is ForcedRollback {}

        let marker = "marker-\(UUID().uuidString)"
        try await storage.blobStore.put(key: marker, bytes: Data())
        let winner = await firstDelivered(blobStream)

        #expect(winner?.key == marker, "Blob observer received a delete event for a rolled-back transaction")

        let stored = try await storage.blobStore.get(key: blobKey)
        #expect(stored != nil, "Blob must still exist after transaction rollback")
    }

    /// A blob deleted in a committed transaction must fire exactly one delete event
    /// for its key, and only after the COMMIT. The put that created the blob runs
    /// before the subscription, so it cannot reach this stream.
    @Test func committedBlobDeleteFiresObserver() async throws {
        let storage = makeStorage()
        try await openSchema(storage)

        let blobKey = "blob-notify/committed-delete/\(UUID().uuidString)"
        // Seed the blob outside any transaction, before subscribing.
        try await storage.blobStore.put(key: blobKey, bytes: Data([0xFF]))

        let blobStream = storage.observer.observeBlobs()

        try await storage.transaction { txn in
            try await txn.blobStore.delete(key: blobKey)
            // Buffered until COMMIT: nothing may be delivered inside the transaction.
            let early = await awaitBlobChanges(blobStream, storage: storage)
            #expect(early.isEmpty, "blob delete delivered before the commit: \(early.count) change(s)")
        }

        let changes = await awaitBlobChanges(blobStream, storage: storage)
        let deletes = changes.filter { $0.key == blobKey && $0.event == .delete }
        #expect(deletes.count == 1, "expected exactly one delete for \(blobKey) after commit, got \(deletes.count)")
        #expect(changes.count == 1, "only the commit's delete may be delivered: \(changes.count) change(s)")
        let stored = try await storage.blobStore.get(key: blobKey)
        #expect(stored == nil, "Committed blob delete must remove the blob")
    }
}

/// A known event must arrive; the bound only guards a broken delivery path.
private func firstDelivered<Element: Sendable>(_ stream: AsyncStream<Element>) async -> Element? {
    await withTaskGroup(of: Element?.self) { group in
        group.addTask {
            for await element in stream { return element }
            return nil
        }
        group.addTask {
            try? await Task.sleep(for: .seconds(10))
            return nil
        }
        let first = await group.next() ?? nil
        group.cancelAll()
        return first
    }
}

/// Reads through a registry marker without committing while an outer transaction
/// is open. FIFO delivery makes its prefix the complete real notification list.
private func awaitBlobChanges(
    _ stream: AsyncStream<BlobChange>, storage: InMemoryStorage
) async -> [BlobChange] {
    let marker = "marker-\(UUID().uuidString)"
    let change = BlobChange(key: marker, event: .put)
    await storage.observerRegistry.notifyBlob(change)
    var changes: [BlobChange] = []
    for await change in stream {
        if change.key == marker { return changes }
        changes.append(change)
    }
    Issue.record("the blob observer marker did not arrive")
    return changes
}
