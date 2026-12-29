// PostgreSQLAffectedRowCountTests.swift
//
// `update` and `delete` return the server's affected-row count on Swift
// PostgreSQL (PERSISTENCEKIT_SPEC B-5), in the pooled store and inside a
// transaction block, as SQLite and InMemory do. The callers
// that decide on the count (the cache's invalidation, the hashing dirty chain,
// QueueKit's claim, the grant revoke) depend on it; the cache, the hashing
// chain and the revoke's conditional write are exercised here too.
//
// Live only, on POSTGRES_TEST_URL; when it is absent each case is a recorded
// skip, or a failure when POSTGRES_TEST_REQUIRED is exactly 1, so only the
// live log proves the cases ran.

@testable import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Foundation
import PersistenceKit
import SubstrateTypes
import Testing

@Suite("PostgreSQL affected-row counts", .serialized)
struct PostgreSQLAffectedRowCountTests {

    private static let schema = SchemaDeclaration(
        kitID: "PostgreSQLAffectedRowCountTests",
        version: 1,
        tables: [
            TableDeclaration(name: "items",
                columns: [.text("id"), .text("tag"), .text("note")],
                primaryKey: ["id"]),
            // The grant revoke's shape: a conditional write on `revoked_at IS NULL`.
            TableDeclaration(name: "grants",
                columns: [.text("id"), .timestamp("revoked_at", nullable: true)],
                primaryKey: ["id"]),
            // A hashable table for the hashing dirty chain.
            TableDeclaration(name: "hashed",
                columns: [ColumnDeclaration(name: "id", type: .uuid), .text("name"),
                          .blob("content_hash", nullable: true)],
                primaryKey: ["id"], hashable: true),
            // A uuid key: the cache serves only `.eq(_, .uuid(key))` reads.
            TableDeclaration(name: "keyed",
                columns: [ColumnDeclaration(name: "id", type: .uuid), .text("note")],
                primaryKey: ["id"]),
        ])

    private static func col(_ name: String) -> Column { Column(table: "items", name: name) }

    /// Run `body` on the test's own database (`.freshPostgreSQLDatabase`) and
    /// close the storage on every path. The trait fails or skips a case with no
    /// server before its body runs, so the URL is set here.
    private func withLiveStorage(
        cache: EstateCacheConfig = .disabled,
        _ body: (PostgreSQLStorage) async throws -> Void
    ) async throws {
        guard let cs = PostgreSQLTestDatabase.url else { return }
        let storage = PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .postgresql(connectionString: cs, poolSize: 1),
            cacheConfig: cache))
        do {
            try await storage.open(schema: Self.schema)
            try await body(storage)
        } catch {
            await storage.close()
            throw error
        }
        await storage.close()
    }

    /// Three rows: two tagged "a", one tagged "b".
    private func plantThreeRows(_ rows: any RowStore) async throws {
        for (id, tag) in [("r1", "a"), ("r2", "a"), ("r3", "b")] {
            _ = try await rows.insert(table: "items",
                values: ["id": .text(id), "tag": .text(tag), "note": .text("before")])
        }
    }

    /// An update of the two "a" rows returns 2, a delete of them returns 2, and
    /// a second update or delete that matches nothing returns 0.
    private func expectCounts(_ rows: any RowStore, _ label: String) async throws {
        let tagged: StoragePredicate = .eq(Self.col("tag"), .text("a"))
        let updated = try await rows.update(table: "items", values: ["note": .text("after")], where: tagged)
        #expect(updated == 2, "\(label): an update of 2 rows returns 2")
        let nothing: StoragePredicate = .eq(Self.col("tag"), .text("none"))
        let updatedNone = try await rows.update(table: "items", values: ["note": .text("x")], where: nothing)
        #expect(updatedNone == 0, "\(label): an update of no row returns 0")
        let deleted = try await rows.delete(table: "items", where: tagged)
        #expect(deleted == 2, "\(label): a delete of 2 rows returns 2")
        let deletedAgain = try await rows.delete(table: "items", where: tagged)
        #expect(deletedAgain == 0, "\(label): a delete of no row returns 0")
        print("\(label): update \(updated), update-none \(updatedNone), delete \(deleted), delete-again \(deletedAgain)")
    }

    @Test(.freshPostgreSQLDatabase) func liveUpdateAndDeleteReturnTheAffectedRowCount() async throws {
        try await withLiveStorage { storage in
            try await plantThreeRows(storage.rowStore)
            try await expectCounts(storage.rowStore, "liveUpdateAndDeleteReturnTheAffectedRowCount")
            let left = try await storage.rowStore.count(table: "items", where: nil)
            #expect(left == 1, "only the \"b\" row is left")
        }
    }

    @Test(.freshPostgreSQLDatabase) func liveUpdateAndDeleteReturnTheAffectedRowCountInsideATransactionBlock() async throws {
        try await withLiveStorage { storage in
            try await storage.transaction(isolation: .serializable) { txn in
                try await plantThreeRows(txn.rowStore)
                try await expectCounts(txn.rowStore,
                    "liveUpdateAndDeleteReturnTheAffectedRowCountInsideATransactionBlock")
            }
            let left = try await storage.rowStore.count(table: "items", where: nil)
            #expect(left == 1, "the block committed: only the \"b\" row is left")
        }
    }

    /// The cache evicts on an update only when the update reports a row
    /// (`CachingRowStore.update`, `count > 0`), so a read through the cache
    /// after an update sees the new value.
    @Test(.freshPostgreSQLDatabase) func liveCacheServesTheUpdatedRowAfterAnUpdate() async throws {
        let cache = EstateCacheConfig(enabled: true, ceilingBytes: 1 << 20, sensitivityThreshold: 0)
        try await withLiveStorage(cache: cache) { storage in
            #expect(storage.rowStore is CachingRowStore, "the cache wraps the PostgreSQL row store")
            let key = UUID()
            _ = try await storage.rowStore.insert(table: "keyed",
                values: ["id": .uuid(key), "note": .text("before")])
            let one: StoragePredicate = .eq(Column(table: "keyed", name: "id"), .uuid(key))
            let before = try await storage.rowStore.query(table: "keyed", where: one)
            #expect(before.first?["note"] == .text("before"))
            let updated = try await storage.rowStore.update(table: "keyed", values: ["note": .text("after")], where: one)
            #expect(updated == 1)
            let after = try await storage.rowStore.query(table: "keyed", where: one)
            #expect(after.first?["note"] == .text("after"), "the cache does not serve the stale row")
            print("liveCacheServesTheUpdatedRowAfterAnUpdate: update \(updated), read \(String(describing: after.first?["note"]))")
        }
    }

    /// The grant revoke's write (GENIUSLOCUSKIT_SPEC B-8 step 3): `revoked_at`
    /// where it is NULL. The first write reports its row, the second matches
    /// none, so `GrantStore.revoke` returns `true` once and audits once on
    /// PostgreSQL.
    @Test(.freshPostgreSQLDatabase) func liveConditionalRevokeWriteCountsOneThenZero() async throws {
        try await withLiveStorage { storage in
            _ = try await storage.rowStore.insert(table: "grants", values: ["id": .text("g1"), "revoked_at": .null])
            let pending: StoragePredicate = .and([
                .eq(Column(table: "grants", name: "id"), .text("g1")),
                .isNull(Column(table: "grants", name: "revoked_at")),
            ])
            let first = try await storage.rowStore.update(
                table: "grants", values: ["revoked_at": .timestamp(Date(timeIntervalSince1970: 1_780_272_001))],
                where: pending)
            let second = try await storage.rowStore.update(
                table: "grants", values: ["revoked_at": .timestamp(Date(timeIntervalSince1970: 1_780_272_002))],
                where: pending)
            #expect(first == 1, "the first revoke writes")
            #expect(second == 0, "the second revoke matches no pending row")
            print("liveConditionalRevokeWriteCountsOneThenZero: first \(first), second \(second)")
        }
    }

    /// `HashingRowStore` emits the dirty chain on an update only when the
    /// update reports a row (`count > 0`), so over PostgreSQL an update of a
    /// hashable row emits its event.
    @Test(.freshPostgreSQLDatabase) func liveHashingRowStoreEmitsTheDirtyChainOnAnUpdate() async throws {
        try await withLiveStorage { storage in
            let events = DirtyChainEvents()
            let config = HashOnWriteConfig(
                hashableTables: ["hashed"],
                hashProvider: { _, _, _ in ContentHash(bytes: [UInt8](repeating: 0xAB, count: 32)) },
                parentChainProvider: { _, _ in (parentNodeId: UUID(), grandparentNodeId: UUID()) })
            let hashing = HashingRowStore(backing: storage.rowStore, config: config,
                                          dirtyChainSink: { await events.append($0) })
            let key = UUID()
            _ = try await hashing.insert(table: "hashed", values: ["id": .uuid(key), "name": .text("before")])
            let updated = try await hashing.update(
                table: "hashed", values: ["name": .text("after")],
                where: .eq(Column(table: "hashed", name: "id"), .uuid(key)))
            #expect(updated == 1)
            let rows = await events.rowIDs
            #expect(rows == [key, key], "one event for the insert, one for the update")
            print("liveHashingRowStoreEmitsTheDirtyChainOnAnUpdate: update \(updated), events \(rows.count)")
        }
    }
}

/// Collects the dirty-chain events a `HashingRowStore` emits.
private actor DirtyChainEvents {
    private(set) var rowIDs: [UUID] = []
    func append(_ event: DirtyChainEvent) { rowIDs.append(event.changedRowId) }
}
