import PersistenceKitSchemaMigrations
import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport

extension MigrateCacheTests {

    @Test("write preimages after ADD COLUMN include the unchanged new column",
          arguments: [false, true])
    func unchangedAddedColumnAfterMigrationHasNoChangedColumns(useUpsert: Bool) async throws {
        let dir = try PersistenceScratchDirectory.directory("migrate-add-column-preimage-shape")
        let estate = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: dir.appendingPathComponent("estate.sqlite"), busyTimeout: 5),
            cacheConfig: .disabled
        ))
        let id = UUID()
        try await estate.open(schema: Self.v2)
        _ = try await estate.rowStore.insert(table: "things", values: ["id": .uuid(id), "name": .text("a")])
        if useUpsert {
            _ = try await estate.rowStore.upsert(
                table: "things", values: ["id": .uuid(id), "name": .text("a")], conflictColumns: ["id"]
            )
        } else {
            _ = try await estate.rowStore.update(table: "things", values: ["name": .text("a")], where: predicate(id))
        }
        let migrated = SchemaDeclaration(
            kitID: Self.v2.kitID, version: 3,
            tables: [TableDeclaration(
                name: "things", columns: [.uuid("id"), .text("name", nullable: true), .text("added", nullable: true)],
                primaryKey: ["id"]
            )],
            migrations: [Migration(fromVersion: 2, toVersion: 3, operations: [
                .addColumn(table: "things", column: .text("added", nullable: true)),
            ])]
        )
        try await migrateSchema(of: estate, to: migrated, admission: mintSchemaUpgradeAdmission())

        let stream = estate.observer.observe(table: "things", events: [.update])
        var changes = stream.makeAsyncIterator()
        if useUpsert {
            _ = try await estate.rowStore.upsert(
                table: "things", values: ["id": .uuid(id), "added": .null], conflictColumns: ["id"]
            )
        } else {
            _ = try await estate.rowStore.update(table: "things", values: ["added": .null], where: predicate(id))
        }
        let change = try #require(await changes.next())
        #expect(try #require(change.changedColumns).isEmpty,
                "the added column was already NULL, so writing NULL must not report a change")
        await estate.close()
    }

    @Test("uncached write preimages after DROP COLUMN preserve empty changed columns",
          arguments: [false, true])
    func uncachedPreimagesAfterDropColumnKeepChangedColumns(useUpsert: Bool) async throws {
        let dir = try PersistenceScratchDirectory.directory("migrate-drop-column-preimage-shape")
        let estate = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: dir.appendingPathComponent("estate.sqlite"), busyTimeout: 5),
            cacheConfig: .disabled
        ))
        let initial = SchemaDeclaration(
            kitID: "MigrateCacheDropPreimage", version: 1,
            tables: [TableDeclaration(
                name: "items", columns: [.uuid("id"), .text("note", nullable: true), .text("val")],
                primaryKey: ["id"]
            )]
        )
        let migrated = SchemaDeclaration(
            kitID: initial.kitID, version: 2,
            tables: [TableDeclaration(
                name: "items", columns: [.uuid("id"), .text("val")], primaryKey: ["id"]
            )],
            migrations: [Migration(fromVersion: 1, toVersion: 2, operations: [
                .dropColumn(table: "items", columnName: "note"),
            ])]
        )
        let id = UUID()
        let idPredicate = StoragePredicate.eq(Column(table: "items", name: "id"), .uuid(id))
        try await estate.open(schema: initial)
        _ = try await estate.rowStore.insert(table: "items", values: [
            "id": .uuid(id), "note": .text("stale-note"), "val": .text("kept"),
        ])
        let write = { () async throws -> Void in
            if useUpsert {
                _ = try await estate.rowStore.upsert(
                    table: "items", values: ["id": .uuid(id), "val": .text("kept")], conflictColumns: ["id"]
                )
            } else {
                let count = try await estate.rowStore.update(
                    table: "items", values: ["val": .text("kept")], where: idPredicate
                )
                #expect(count == 1, "the update matches the seeded row")
            }
        }
        try await write()
        try await migrateSchema(of: estate, to: migrated, admission: mintSchemaUpgradeAdmission())

        let stream = estate.observer.observe(table: "items", events: [.update])
        try await write()
        let received = await withTaskGroup(of: TableChange?.self) { group in
            group.addTask {
                for await change in stream { return change }
                return nil
            }
            group.addTask {
                try? await Task.sleep(for: .seconds(10))
                return nil
            }
            let result = await group.next() ?? nil
            group.cancelAll()
            return result
        }
        let change = try #require(received, "the no-op write must emit an update")
        #expect(change.rowKey == id)
        #expect(try #require(change.changedColumns).isEmpty,
                "writing the same surviving values after dropping note must not report a change")
        let after = try #require(try await estate.rowStore.query(
            table: "items", where: idPredicate, orderBy: [], limit: 1, offset: nil
        ).first)
        #expect(Set(after.values.keys) == Set(["id", "val"]),
                "the row must have exactly the surviving table columns")
        #expect(after["id"] == .uuid(id))
        #expect(after["val"] == .text("kept"))
        #expect(after["note"] == nil, "the migration dropped the middle column")
        await estate.close()
    }
}
