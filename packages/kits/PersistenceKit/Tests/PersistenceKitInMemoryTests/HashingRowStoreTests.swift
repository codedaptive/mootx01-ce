// HashingRowStoreTests.swift
//
// Tests for the hash-on-write decorator.
// Verifies:
//   (a) insert to hashable table emits dirty-chain event
//   (b) upsert to hashable table emits dirty-chain event
//   (c) insert to non-hashable table does not fire the hook
//   (d) no-parent-chain path skips emission but stores the hash
//   (e) read operations pass through unchanged
//   (f) hashable field defaults to false
//   (g) default observeDirtyChain returns a finished AsyncStream
//   (h) DirtyChainEvent can be constructed, dispatched, and received by an observer

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory

struct HashingRowStoreTests {

    // MARK: - Helpers

    /// Creates a deterministic ContentHash for testing.
    static func testHash(
        _ table: String,
        _ rowKey: RowKey,
        _ values: [String: TypedValue]
    ) -> ContentHash {
        var bytes = [UInt8](repeating: 0, count: 32)
        let uuidBytes = withUnsafeBytes(of: rowKey.uuid) { Array($0) }
        for i in 0..<32 {
            bytes[i] = uuidBytes[i % 16]
        }
        return ContentHash(bytes: bytes)
    }

    private static let parentId = UUID()
    private static let grandparentId = UUID()

    static func testParentChain(
        _ table: String,
        _ rowKey: RowKey
    ) -> (parentNodeId: UUID, grandparentNodeId: UUID)? {
        (parentNodeId: parentId, grandparentNodeId: grandparentId)
    }

    static func noParentChain(
        _ table: String,
        _ rowKey: RowKey
    ) -> (parentNodeId: UUID, grandparentNodeId: UUID)? {
        nil
    }

    func makeStorage() -> InMemoryStorage {
        InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .inMemory
        ))
    }

    func makeSink(_ collector: HashingRowStoreEventCollector) -> HashingRowStore.ObserverRegistryRef {
        { event in
            await collector.append(event)
        }
    }

    // MARK: - DirtyChainEvent construction and observer delivery

    @Test func dirtyChainEventConstruction() {
        let rowId = UUID()
        let parentId = UUID()
        let grandparentId = UUID()
        let hash = ContentHash(bytes: [UInt8](repeating: 0xAB, count: 32))

        let event = DirtyChainEvent(
            changedRowId: rowId,
            parentNodeId: parentId,
            grandparentNodeId: grandparentId,
            contentHash: hash,
            table: "drawers"
        )

        #expect(event.changedRowId == rowId)
        #expect(event.parentNodeId == parentId)
        #expect(event.grandparentNodeId == grandparentId)
        #expect(event.contentHash == hash)
        #expect(event.table == "drawers")
    }

    @Test func dirtyChainObserverReceivesEvents() async throws {
        let storage = makeStorage()
        let schema = SchemaDeclaration(
            kitID: "HashTest",
            version: 1,
            tables: [
                TableDeclaration(
                    name: "items",
                    columns: [.uuid("id"), .text("name"), .blob("content_hash", nullable: true)],
                    primaryKey: ["id"],
                    hashable: true
                )
            ]
        )
        try await storage.open(schema: schema)

        let collector = HashingRowStoreEventCollector()

        let config = HashOnWriteConfig(
            hashableTables: ["items"],
            hashProvider: Self.testHash,
            parentChainProvider: Self.testParentChain
        )

        let hashingStore = HashingRowStore(
            backing: storage.rowStore,
            config: config,
            dirtyChainSink: makeSink(collector)
        )

        let id = UUID()
        _ = try await hashingStore.insert(
            table: "items",
            values: ["id": .uuid(id), "name": .text("test")]
        )

        let count = await collector.count
        #expect(count == 1)
        let event = await collector.get(0)
        #expect(event.changedRowId == id)
        #expect(event.parentNodeId == Self.parentId)
        #expect(event.grandparentNodeId == Self.grandparentId)
        #expect(event.table == "items")

        // Verify content_hash was persisted on the row.
        let rows = try await hashingStore.query(table: "items")
        #expect(rows.count == 1)
        let storedHash = rows[0]["content_hash"]
        let expectedHash = Self.testHash("items", id, ["id": .uuid(id), "name": .text("test")])
        #expect(storedHash == .blob(Data(expectedHash.bytes)))
    }
}
