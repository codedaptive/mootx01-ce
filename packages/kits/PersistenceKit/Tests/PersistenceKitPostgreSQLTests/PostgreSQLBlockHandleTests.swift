// PostgreSQLBlockHandleTests.swift
//
// PostgreSQL counterpart of BlockHandleAtomicityTests (PERSISTENCEKIT_SPEC B-2a): the
// block's row store is the cache decorator over the transaction's own row
// store, so its writes are on the transaction's connection and a failed block
// rolls them back. Pool size 1: the block's writes need no second connection,
// so they neither stall nor fail.
//
// Live on POSTGRES_TEST_URL; each case runs on a database of its own
// (`.freshPostgreSQLDatabase`). When absent each case is a recorded skip, or a
// failure when POSTGRES_TEST_REQUIRED is exactly 1.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport

private struct RolledBack: Error {}

struct PostgreSQLBlockHandleTests {

    private func makeStorage(_ cs: String, cache: EstateCacheConfig) -> PostgreSQLStorage {
        PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .postgresql(connectionString: cs, poolSize: 1),
            cacheConfig: cache))
    }

    private static let schema = SchemaDeclaration(
        kitID: "BlockHandle",
        version: 1,
        tables: [TableDeclaration(name: "items",
            columns: [.uuid("id"), .text("val", nullable: true)],
            primaryKey: ["id"])])

    private func val(_ rows: any RowStore, _ id: UUID) async throws -> String? {
        let found = try await rows.query(table: "items", where: .eq(Column(table: "items", name: "id"), .uuid(id)),
                                         orderBy: [], limit: 1, offset: nil)
        guard let row = found.first else { return nil }
        if case .text(let text) = row["val"] { return text }
        return nil
    }

    @Test(.freshPostgreSQLDatabase, arguments: [true, false])
    func failedBlockRollsBackWritesThroughItsHandleOnOneConnection(_ cached: Bool) async throws {
        guard let cs = PostgreSQLTestDatabase.url else { return }
        let storage = makeStorage(cs, cache: cached
            ? EstateCacheConfig(enabled: true, ceilingBytes: 0, sensitivityThreshold: 2) : .disabled)
        try await storage.open(schema: Self.schema)
        let id = UUID()
        _ = try await storage.rowStore.insert(table: "items", values: ["id": .uuid(id), "val": .text("a")])
        #expect(try await val(storage.rowStore, id) == "a")
        await #expect(throws: RolledBack.self) {
            try await storage.transaction { txn in
                #expect((txn.rowStore is CachingRowStore) == cached)
                _ = try await txn.rowStore.update(table: "items", values: ["val": .text("b")],
                                                  where: .eq(Column(table: "items", name: "id"), .uuid(id)))
                #expect(try await val(txn.rowStore, id) == "b")
                throw RolledBack()
            }
        }
        #expect(try await val(storage.rowStore, id) == "a")
        await storage.close()
    }
}
