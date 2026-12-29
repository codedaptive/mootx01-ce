// BlockHandleAtomicityTests.swift
//
// A transaction block's handles are the storage's decorators over the
// transaction's own handles (PERSISTENCEKIT_SPEC B-2a). A block that fails
// rolls back every write it made through them: cached or plain. The shared
// row cache never serves a row the rolled-back transaction changed.
//
// Runs on SQLite and InMemory. The PostgreSQL counterpart is in
// PersistenceKitPostgreSQLTests (gated on POSTGRES_TEST_URL).

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitInMemory
import PersistenceKitTestSupport

private struct RolledBack: Error {}

@Suite("BlockHandleAtomicityTests", .timeLimit(.minutes(1)), .persistenceScratchDirectory)
struct BlockHandleAtomicityTests {

    private static let schema = SchemaDeclaration(
        kitID: "BlockHandleAtomicity",
        version: 1,
        tables: [TableDeclaration(name: "items",
            columns: [.uuid("id"), .text("val", nullable: true)],
            primaryKey: ["id"])])

    private static let cached = EstateCacheConfig(enabled: true, ceilingBytes: 0, sensitivityThreshold: 2)

    private func makeStorage(_ backend: GateBackend, cache: EstateCacheConfig) async throws -> any Storage {
        switch backend {
        case .sqlite:
            let dir = try PersistenceScratchDirectory.directory("block-handle")
            let storage = try SQLiteStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .sqlite(url: dir.appendingPathComponent("b.sqlite"), busyTimeout: 5),
                cacheConfig: cache))
            try await storage.open(schema: Self.schema)
            return storage
        case .inMemory:
            let storage = InMemoryStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .inMemory, cacheConfig: cache))
            try await storage.open(schema: Self.schema)
            return storage
        }
    }

    private func val(_ rows: any RowStore, _ id: UUID) async throws -> String? {
        let found = try await rows.query(table: "items", where: .eq(Column(table: "items", name: "id"), .uuid(id)),
                                         orderBy: [], limit: 1, offset: nil)
        guard let row = found.first else { return nil }
        if case .text(let text) = row["val"] { return text }
        return nil
    }

    /// Cached storage: the block's row store is the cache decorator over the
    /// transaction's own row store. Its write evicts the shared entry, so a
    /// read made during the block does not see the pre-transaction value from
    /// the cache. A failed block rolls the write back, and the read that cached
    /// the uncommitted value during the block is evicted with it.
    @Test(arguments: GateBackend.allCases)
    func cachedBlockRollsBackAndLeavesNoStaleCacheEntry(_ backend: GateBackend) async throws {
        let storage = try await makeStorage(backend, cache: Self.cached)
        #expect(storage.rowStore is CachingRowStore, "precondition: the cache decorator is on")
        let id = UUID()
        let inserted = UUID()
        _ = try await storage.rowStore.insert(table: "items", values: ["id": .uuid(id), "val": .text("a")])
        #expect(try await val(storage.rowStore, id) == "a")  // now cached

        await #expect(throws: RolledBack.self) {
            try await storage.transaction { txn in
                #expect(txn.rowStore is CachingRowStore, "the block's row store must be the cache decorator")
                _ = try await txn.rowStore.update(table: "items", values: ["val": .text("b")],
                                                  where: .eq(Column(table: "items", name: "id"), .uuid(id)))
                _ = try await txn.rowStore.insert(table: "items", values: ["id": .uuid(inserted), "val": .text("c")])
                // The block reads its own write through its handle.
                #expect(try await val(txn.rowStore, id) == "b")
                // The block's write evicted the shared entry: the public row
                // store reads the open transaction's row (this task owns it)
                // instead of the cached "a", and caches it.
                #expect(try await val(storage.rowStore, id) == "b")
                throw RolledBack()
            }
        }
        // Rolled back: the update and the insert are gone, and the "b" cached
        // during the block was evicted when it ended.
        #expect(try await val(storage.rowStore, id) == "a")
        #expect(try await val(storage.rowStore, inserted) == nil)
    }

    /// A committed block's writes are visible through the cache afterwards.
    @Test(arguments: GateBackend.allCases)
    func cachedBlockCommitIsVisibleThroughTheCache(_ backend: GateBackend) async throws {
        let storage = try await makeStorage(backend, cache: Self.cached)
        let id = UUID()
        _ = try await storage.rowStore.insert(table: "items", values: ["id": .uuid(id), "val": .text("a")])
        #expect(try await val(storage.rowStore, id) == "a")
        try await storage.transaction { txn in
            _ = try await txn.rowStore.update(table: "items", values: ["val": .text("b")],
                                              where: .eq(Column(table: "items", name: "id"), .uuid(id)))
        }
        #expect(try await val(storage.rowStore, id) == "b")
    }

    /// Plain storage: a failed block rolls back the writes made through its
    /// row, blob and audit handles.
    @Test(arguments: GateBackend.allCases)
    func plainBlockRollsBackEveryHandle(_ backend: GateBackend) async throws {
        let storage = try await makeStorage(backend, cache: .disabled)
        let id = UUID()
        let auditBefore = try await storage.auditLog.count()
        await #expect(throws: RolledBack.self) {
            try await storage.transaction { txn in
                _ = try await txn.rowStore.insert(table: "items", values: ["id": .uuid(id), "val": .text("x")])
                try await txn.blobStore.put(key: "block-handle", bytes: Data([1, 2, 3]))
                try await txn.auditLog.append(AuditEvent(
                    eventID: UUID(), estateUuid: UUID(), rowId: id,
                    hlc: HLC(physicalTime: 1000, logicalCount: 0, nodeID: 1), verb: "capture",
                    beforeBitmaps: nil, afterBitmaps: (1, 2, 4),
                    beforeLatticeAnchor: nil, afterLatticeAnchor: LatticeAnchor(udcCode: 0), actor: "test"))
                throw RolledBack()
            }
        }
        #expect(try await val(storage.rowStore, id) == nil)
        #expect(try await storage.blobStore.exists(key: "block-handle") == false)
        #expect(try await storage.auditLog.count() == auditBefore)
    }
}
