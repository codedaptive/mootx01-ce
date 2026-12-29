import PersistenceKitSchemaMigrations
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
import PersistenceKitTestSupport

extension SchemaKitRenameTests {

    func seedDrawer(_ storage: SQLiteStorage, refID: UUID) async throws {
        _ = try await storage.rowStore.insert(table: "drawers", values: [
            "id": .uuid(UUID()), "name": .text("drawer"), "ref_id": .uuid(refID),
        ])
    }

    func expectRefIDShape(_ storage: SQLiteStorage, refID: UUID) async throws {
        let rows = try await storage.rowStore.query(table: "drawers", where: nil)
        let row = try #require(rows.first)
        #expect(Set(row.values.keys) == Set(["id", "name", "ref_id"]),
                "the typed read must return the migrated column set")
        #expect(row["ref_id"] == .uuid(refID), "the typed read must decode ref_id as a uuid")

        let snapshot = try await storage.captureInventorySnapshot()
        let drawer = try #require(snapshot.drawers.first)
        #expect(Set(drawer.values.keys) == Set(["id", "name", "ref_id"]),
                "the inventory snapshot must carry the migrated column set")
        #expect(drawer["ref_id"] == .uuid(refID),
                "the inventory snapshot must decode ref_id as a uuid")
    }

    func expectRefusedThenSeedRow(_ storage: SQLiteStorage, _ target: SchemaDeclaration) async throws {
        var present: [String: Bool] = [:]
        for table in target.tables { present[table.name] = try await storage.tableExists(table.name) }
        await #expect(throws: StorageError.frozenSchemaRequiresMigration(kitID: target.kitID, storedVersion: 0, declaredVersion: target.version)) {
            try await migrateSchema(of: storage, to: target, admission: mintSchemaUpgradeAdmission())
        }
        #expect(try await storage.schemaLedgerVersion(for: target.kitID) == .version(0))
        for table in target.tables { #expect(try await storage.tableExists(table.name) == present[table.name]) }
        try await storage.open(schema: SchemaDeclaration(kitID: target.kitID, version: 1, tables: []))
        #expect(try await storage.currentSchemaVersion(for: target.kitID) == 1)
    }

    func expectNotOwner(_ storage: SQLiteStorage, kitID: String, version: Int) async {
        let target = Self.changedLayout(kitID: kitID, version: version)
        do {
            if try await storage.currentSchemaVersion(for: kitID) == 0 {
                try await expectRefusedThenSeedRow(storage, target)
            }
            try await migrateSchema(of: storage, to: target, admission: mintSchemaUpgradeAdmission())
            Issue.record("\(kitID) must not own drawers, so its differing layout must be refused")
        } catch StorageError.constraintViolation(let detail) {
            #expect(detail.contains("conflicting declarations"),
                    "the refusal must name the conflicting declarations (\(detail))")
            #expect(detail.contains("drawers"), "the refusal must name drawers (\(detail))")
        } catch {
            Issue.record("expected a constraintViolation for \(kitID), got \(error)")
        }
    }

    func seedBaseDrawer(_ storage: SQLiteStorage) async throws {
        _ = try await storage.rowStore.insert(table: "drawers", values: [
            "id": .uuid(UUID()), "name": .text("base drawer"),
        ])
    }

    func expectBaseShape(_ storage: SQLiteStorage) async throws {
        let rows = try await storage.rowStore.query(table: "drawers", where: nil)
        let row = try #require(rows.first)
        #expect(Set(row.values.keys) == Set(["id", "name"]),
                "the typed read must return the base column set")

        let snapshot: InventorySnapshot
        do {
            snapshot = try await storage.captureInventorySnapshot()
        } catch {
            Issue.record("the inventory snapshot must read the rolled-back layout, but it threw \(error)")
            return
        }
        let drawer = try #require(snapshot.drawers.first)
        #expect(Set(drawer.values.keys) == Set(["id", "name"]),
                "the inventory snapshot must carry the base column set")
    }
}
