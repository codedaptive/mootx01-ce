// TransactionBoundaryTests.swift
//
// The transaction boundary is the block-scoped `Storage.transaction { }`;
// RowStore has no explicit begin/commit/rollback. Verifies:
//   - a block's writes through the shared `storage.rowStore` commit together
//   - a block that throws discards them
//   - with the CachingRowStore decorator, both outcomes read back correctly
//   - InMemoryStorage behaves the same

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitInMemory
import PersistenceKitTestSupport

private struct BlockFailure: Error {}

@Suite("TransactionBoundaryTests", .persistenceScratchDirectory)
struct TransactionBoundaryTests {
    private func makeSchema() -> SchemaDeclaration {
        SchemaDeclaration(
            kitID: "TxnTest",
            version: 1,
            tables: [
                TableDeclaration(
                    name: "items",
                    columns: [
                        .uuid("id"),
                        .text("val", nullable: true)
                    ],
                    primaryKey: ["id"]
                )
            ]
        )
    }

    private func freshDBURL() -> URL {
        PersistenceScratchDirectory.url("test.sqlite")
    }

    private func makeSQLiteStorage() async throws -> SQLiteStorage {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: freshDBURL(), busyTimeout: 5.0)
        ))
        try await storage.open(schema: makeSchema())
        return storage
    }

    private func makeCachingSQLiteStorage() async throws -> SQLiteStorage {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: freshDBURL(), busyTimeout: 5.0),
            cacheConfig: EstateCacheConfig(
                enabled: true,
                ceilingBytes: 1_024 * 1_024,
                sensitivityThreshold: 2
            )
        ))
        try await storage.open(schema: makeSchema())
        return storage
    }

    private func rowValues(id: UUID, val: String) -> [String: TypedValue] {
        ["id": .uuid(id), "val": .text(val)]
    }

    // MARK: - Commit

    @Test("a block's writes through storage.rowStore commit together")
    func commitPersistsRows() async throws {
        let storage = try await makeSQLiteStorage()
        let rowStore = storage.rowStore
        let id = UUID()
        try await storage.transaction { _ in
            _ = try await rowStore.insert(table: "items", values: rowValues(id: id, val: "hello"))
        }
        let rows = try await rowStore.query(table: "items", where: nil)
        #expect(rows.count == 1)
        #expect(rows.first?["id"] == .uuid(id))
    }

    // MARK: - Rollback

    @Test("a block that throws discards its writes")
    func rollbackDiscardsRows() async throws {
        let storage = try await makeSQLiteStorage()
        let rowStore = storage.rowStore
        let id = UUID()
        await #expect(throws: BlockFailure.self) {
            try await storage.transaction { _ in
                _ = try await rowStore.insert(table: "items", values: rowValues(id: id, val: "discard"))
                throw BlockFailure()
            }
        }
        let rows = try await rowStore.query(table: "items", where: nil)
        #expect(rows.isEmpty)
    }

    // MARK: - Batch inserts inside one block

    /// Row writes are direct SQL that never open their own BEGIN, so five inserts
    /// inside one block run in that block and commit atomically.
    @Test("batch inserts inside one transaction block commit together")
    func batchInsertsInsideBlockSucceed() async throws {
        let storage = try await makeSQLiteStorage()
        let rowStore = storage.rowStore
        let ids = (0..<5).map { _ in UUID() }
        try await storage.transaction { _ in
            for (i, id) in ids.enumerated() {
                _ = try await rowStore.insert(table: "items", values: rowValues(id: id, val: "batch-\(i)"))
            }
        }
        let rows = try await rowStore.query(table: "items", where: nil)
        #expect(rows.count == 5, "All 5 batch rows must persist; got \(rows.count)")
    }

    // MARK: - CachingRowStore

    @Test("CachingRowStore: a block's writes commit and read back")
    func cachingRowStoreCommit() async throws {
        let storage = try await makeCachingSQLiteStorage()
        #expect(storage.rowStore is CachingRowStore, "Expected CachingRowStore for enabled cache config")
        let rowStore = storage.rowStore
        let id = UUID()
        try await storage.transaction { _ in
            _ = try await rowStore.insert(table: "items", values: rowValues(id: id, val: "cached"))
        }
        let rows = try await rowStore.query(table: "items", where: nil)
        #expect(rows.count == 1)
        #expect(rows.first?["id"] == .uuid(id))
    }

    @Test("CachingRowStore: a failed block's writes do not read back")
    func cachingRowStoreRollback() async throws {
        let storage = try await makeCachingSQLiteStorage()
        let rowStore = storage.rowStore
        let id = UUID()
        await #expect(throws: BlockFailure.self) {
            try await storage.transaction { _ in
                _ = try await rowStore.insert(table: "items", values: rowValues(id: id, val: "discard"))
                throw BlockFailure()
            }
        }
        let rows = try await rowStore.query(table: "items", where: nil)
        #expect(rows.isEmpty)
    }

    // MARK: - InMemoryStorage

    @Test("InMemoryStorage: commit keeps a block's writes, a throw discards them")
    func inMemoryBlock() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .inMemory
        ))
        try await storage.open(schema: makeSchema())
        let rowStore = storage.rowStore
        let kept = UUID(), dropped = UUID()
        try await storage.transaction { _ in
            _ = try await rowStore.insert(table: "items", values: rowValues(id: kept, val: "mem"))
        }
        await #expect(throws: BlockFailure.self) {
            try await storage.transaction { _ in
                _ = try await rowStore.insert(table: "items", values: rowValues(id: dropped, val: "gone"))
                throw BlockFailure()
            }
        }
        let rows = try await rowStore.query(table: "items", where: nil)
        #expect(rows.map { $0["id"] } == [.uuid(kept)])
    }
}
