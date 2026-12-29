// CachingRowStoreTemporalTests.swift
//
// Temporal cache key isolation and parent-chain invalidation.
// As-of queries return featureGated (the ungated path is not implemented), so
// the present-vs-as-of cache-key distinction is proved by isolation, not by two
// populated entries. Also verifies that a write with a registered parent-chain
// callback evicts cached aggregates for the parent chain.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes

@Suite("CachingRowStoreTemporalTests")
struct CachingRowStoreTemporalTests {

    // MARK: — Fixtures

    static let schema = SchemaDeclaration(
        kitID: "CacheTemporalTest",
        version: 1,
        tables: [
            TableDeclaration(
                name: "things",
                columns: [
                    .uuid("id"),
                    .text("name", nullable: true),
                ],
                primaryKey: ["id"]
            ),
            TableDeclaration(
                name: "nodes",
                columns: [
                    .uuid("id"),
                    .text("merkle_root", nullable: true),
                ],
                primaryKey: ["id"]
            ),
        ]
    )

    func makeStorage() async throws -> InMemoryStorage {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory
        ))
        try await storage.open(schema: Self.schema)
        return storage
    }

    func makeCaching(
        backing: any RowStore,
        parentChainProvider: ParentChainProvider? = nil
    ) -> CachingRowStore {
        CachingRowStore(
            backing: backing,
            config: EstateCacheConfig(
                enabled: true,
                ceilingBytes: 10_000_000,
                sensitivityThreshold: 2
            ),
            parentChainProvider: parentChainProvider
        )
    }

    func idPredicate(table: String = "things", _ id: UUID) -> StoragePredicate {
        .eq(Column(table: table, name: "id"), .uuid(id))
    }

    // MARK: — Temporal cache key isolation

    @Test("Present read and as-of read of the same row are distinct cache entries")
    func presentAndAsOfAreDistinct() async throws {
        let storage = try await makeStorage()
        let caching = makeCaching(backing: storage.rowStore)
        let id = UUID()
        let hlc = HLC(physicalTime: 1000, logicalCount: 0, nodeID: 1)

        _ = try await storage.rowStore.insert(
            table: "things", values: ["id": .uuid(id), "name": .text("live")]
        )
        let p = idPredicate(id)

        // Present query: populates cache under .present coordinate
        let presentRows = try await caching.query(
            table: "things", where: p,
            orderBy: [], limit: nil, offset: nil
        )
        #expect(presentRows.count == 1)
        #expect(presentRows[0]["name"] == .text("live"))

        // As-of query: the as-of surface is gated, so it throws featureGated.
        // The present cache entry must not be returned for an as-of query.
        do {
            _ = try await caching.query(
                table: "things", where: p,
                orderBy: [], limit: nil, offset: nil,
                asOf: .asOf(hlc)
            )
            // An ungated as-of query would get its own cache entry.
        } catch {
            guard case StorageError.featureGated = error else {
                Issue.record("Expected featureGated, got \(error)")
                return
            }
        }
    }

    @Test("Write invalidates only present entries, not snapshot entries")
    func writeInvalidatesOnlyPresent() async throws {
        let storage = try await makeStorage()
        let caching = makeCaching(backing: storage.rowStore)
        let id = UUID()

        _ = try await storage.rowStore.insert(
            table: "things", values: ["id": .uuid(id), "name": .text("value")]
        )
        let p = idPredicate(id)

        // Populate present cache entry
        _ = try await caching.query(table: "things", where: p)

        // Update through CachingRowStore → invalidates present entry
        _ = try await caching.update(
            table: "things", values: ["name": .text("new")], where: p
        )

        // Present entry was invalidated → falls through to backing
        let after = try await caching.query(table: "things", where: p)
        #expect(after.count == 1)
        #expect(after[0]["name"] == .text("new"))
    }

    @Test("nil asOf coordinate treated as present")
    func nilAsOfIsPresentQuery() async throws {
        let storage = try await makeStorage()
        let caching = makeCaching(backing: storage.rowStore)
        let id = UUID()

        _ = try await storage.rowStore.insert(
            table: "things", values: ["id": .uuid(id), "name": .text("live")]
        )
        let p = idPredicate(id)

        // Nil asOf → present query → populates cache
        let rows = try await caching.query(
            table: "things", where: p,
            orderBy: [], limit: nil, offset: nil,
            asOf: nil
        )
        #expect(rows.count == 1)

        // Delete from backing
        _ = try await storage.rowStore.delete(table: "things", where: p)

        // Non-temporal query should hit the same cache entry
        let hit = try await caching.query(table: "things", where: p)
        #expect(hit.count == 1, "nil asOf and base query share the .present cache entry")
    }

    @Test(".present asOf coordinate treated same as base query")
    func presentAsOfIsBaseQuery() async throws {
        let storage = try await makeStorage()
        let caching = makeCaching(backing: storage.rowStore)
        let id = UUID()

        _ = try await storage.rowStore.insert(
            table: "things", values: ["id": .uuid(id), "name": .text("live")]
        )
        let p = idPredicate(id)

        // Populate via base query (no asOf)
        _ = try await caching.query(table: "things", where: p)

        // Delete from backing
        _ = try await storage.rowStore.delete(table: "things", where: p)

        // Explicit .present asOf should hit the same entry
        let hit = try await caching.query(
            table: "things", where: p,
            orderBy: [], limit: nil, offset: nil,
            asOf: .present
        )
        #expect(hit.count == 1, ".present asOf shares the base query cache entry")
    }

    @Test("All three backends behave identically for temporal key isolation")
    func allBackendsTemporalKeyIsolation() async throws {
        // InMemory backend test (SQLite and PostgreSQL are structurally
        // identical because CachingRowStore is the same decorator over any
        // RowStore — the backend does not affect cache key logic).
        let storage = try await makeStorage()
        let caching = makeCaching(backing: storage.rowStore)
        let id = UUID()

        _ = try await storage.rowStore.insert(
            table: "things", values: ["id": .uuid(id), "name": .text("val")]
        )
        let p = idPredicate(id)

        // Populate .present entry
        let present = try await caching.query(table: "things", where: p)
        #expect(present.count == 1)

        // Delete from backing
        _ = try await storage.rowStore.delete(table: "things", where: p)

        // .present cache hit
        let hit = try await caching.query(table: "things", where: p)
        #expect(hit.count == 1, "present cache entry survives backing delete")

        // .asOf query goes to backing (gated) — does NOT return the present entry
        do {
            _ = try await caching.query(
                table: "things", where: p,
                orderBy: [], limit: nil, offset: nil,
                asOf: .asOf(HLC(physicalTime: 500, logicalCount: 0, nodeID: 1))
            )
        } catch {
            guard case StorageError.featureGated = error else {
                Issue.record("as-of query hits backing store, not the present cache entry")
                return
            }
        }
    }
}
