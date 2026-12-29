@testable import PersistenceKitSchemaMigrationsTestSupport
import PersistenceKitSchemaMigrations
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import Testing

extension MigrateFailureDeclarationsSQLiteTests {


    @Test func sqliteLaterHopFailureOutsideTransactionKeepsCommittedLayout() async throws {
        let url = PersistenceScratchDirectory.url("later-hop-failure.sqlite")
        let storage = try makeStorage(url)
        try await storage.migrate(to: MigrationLayouts.baseLayout())
        let seeded = try await seedRecord(storage)

        do {
            try await migrateSchema(of: storage, to: MigrationLayouts.laterHopFailingLayout(), admission: mintSchemaUpgradeAdmission())
            Issue.record("a later hop whose second operation fails must throw")
        } catch StorageError.migrationFailed(let version, _) {
            #expect(version == 3, "the failed hop is the 2 to 3 hop, so the error names version 3 (\(version))")
        } catch {
            Issue.record("expected migrationFailed from the later hop, got \(error)")
        }
        try await expectCommittedHopKept(storage, seeded: seeded)
        await storage.close()
    }

    @Test func sqliteLaterHopFailureCaughtThenCommittedKeepsCommittedLayout() async throws {
        let url = PersistenceScratchDirectory.url("later-hop-failure-committed.sqlite")
        let storage = try makeStorage(url)
        try await storage.migrate(to: MigrationLayouts.baseLayout())
        let seeded = try await seedRecord(storage)

        try await storage.transaction { _ in
            do {
                try await migrateSchema(of: storage, to: MigrationLayouts.laterHopFailingLayout(), admission: mintSchemaUpgradeAdmission())
                Issue.record("a later hop whose second operation fails must throw")
            } catch StorageError.migrationFailed(let version, _) {
                #expect(version == 3, "the failed hop is the 2 to 3 hop, so the error names version 3 (\(version))")
            } catch {
                Issue.record("expected migrationFailed from the later hop, got \(error)")
            }
        }
        try await expectCommittedHopKept(storage, seeded: seeded)
        await storage.close()
    }

    @Test func sqliteLaterHopFailureOnReopenedEstateKeepsCommittedLayout() async throws {
        let url = PersistenceScratchDirectory.url("later-hop-reopened.sqlite")
        let first = try makeStorage(url)
        try await first.open(schema: MigrationLayouts.baseLayout())
        let seeded = try await seedRecord(first)
        await first.close()

        let reopened = try makeStorage(url)
        do {
            do {
                try await migrateSchema(of: reopened, to: MigrationLayouts.laterHopFailingLayout(), admission: mintSchemaUpgradeAdmission())
                Issue.record("the 2 to 3 hop must fail on the reopened estate")
            } catch StorageError.migrationFailed(let version, _) {
                #expect(version == 3)
            }
            let rows = try await reopened.rowStore.query(table: "records")
            #expect(rows.count == 1)
            #expect(rows.first?["id"] == .uuid(seeded))
            #expect(rows.first?["name"] == .text("seed"))
            #expect(rows.first?["score"] == nil)
            #expect(rows.first?["tag"] == nil)
            try await expectCommittedHopKept(reopened, seeded: seeded)
            #expect(try rawNames(at: url, MigrationLayouts.recordsColumns) == ["id", "name", "ref_id"])
        } catch {
            await reopened.close()
            throw error
        }
        await reopened.close()
    }

    @Test func sqliteRolledBackDropTableRestoresPrunedTableAndOwner() async throws {
        let url = PersistenceScratchDirectory.url("rolled-back-drop.sqlite")
        let storage = try makeStorage(url)
        try await storage.open(schema: SchemaDeclaration(
            kitID: MigrationLayouts.kitID, version: 1, tables: [MigrationLayouts.baseRecords, MigrationLayouts.sideTable]))
        await expectRegistryHoldsBaseLayout(storage)
        await #expect(throws: Rollback.self) {
            try await storage.transaction { _ in
                try await migrateSchema(of: storage, to: SchemaDeclaration(
                    kitID: MigrationLayouts.kitID, version: 2, tables: [MigrationLayouts.sideTable],
                    migrations: [Migration(fromVersion: 1, toVersion: 2,
                        operations: [.dropTable(name: "records")])]), admission: mintSchemaUpgradeAdmission())
                #expect(try rawNames(at: url, MigrationLayouts.tableList).contains("side_table"))
                do {
                    try await storage.migrate(to: SchemaDeclaration(
                        kitID: "DropProbe", version: 1, tables: [MigrationLayouts.changedRecords]))
                } catch {
                    Issue.record("the committed DropTable must prune records and its owner before rollback; got \(error)")
                }
                throw Rollback()
            }
        }
        #expect(try await storage.currentSchemaVersion(for: MigrationLayouts.kitID) == 1)
        #expect(try rawNames(at: url, MigrationLayouts.recordsColumns) == ["id", "name"])
        await expectRegistryHoldsBaseLayout(storage)
        await storage.close()
    }
}
