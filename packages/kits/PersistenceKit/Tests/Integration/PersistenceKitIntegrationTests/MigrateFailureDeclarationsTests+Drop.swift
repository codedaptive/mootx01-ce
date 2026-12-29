@testable import PersistenceKitSchemaMigrationsTestSupport
import PersistenceKitSchemaMigrations
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import Testing

extension MigrateFailureDeclarationsSQLiteTests {


    @Test func sqliteForeignCommittedDropKeepsOwnerDeclaration() async throws {
        let url = PersistenceScratchDirectory.url("foreign-drop-failing.sqlite")
        let storage = try makeStorage(url)
        try await storage.open(schema: MigrationLayouts.baseLayout())
        try await storage.open(schema: SchemaDeclaration(kitID: MigrationLayouts.dropKitID, version: 1, tables: [],
            migrations: [Migration(fromVersion: 0, toVersion: 1, operations: [])]))
        #expect(try await storage.currentSchemaVersion(for: MigrationLayouts.dropKitID) == 1)

        do {
            try await migrateSchema(of: storage, to: MigrationLayouts.foreignDropFailingLayout(), admission: mintSchemaUpgradeAdmission())
            Issue.record("a hop whose statement fails must throw")
        } catch StorageError.migrationFailed(let version, _) {
            #expect(version == 3, "the failed hop is the 2 to 3 hop, so the error names version 3 (\(version))")
        } catch {
            Issue.record("expected migrationFailed from the failed foreign hop, got \(error)")
        }
        #expect(try await storage.currentSchemaVersion(for: MigrationLayouts.dropKitID) == 2,
                "DropKit's stored version must be its last committed hop, 2")
        let tables = try rawNames(at: url, MigrationLayouts.tableList)
        #expect(!tables.contains("records"), "the committed DropKit DROP must have dropped records from disk")
        let id = UUID()
        do {
            var db: OpaquePointer?
            let opened = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE, nil)
            defer { sqlite3_close(db) }
            guard opened == SQLITE_OK else {
                throw StorageError.backendError(underlying: "raw recreate open failed: \(opened)")
            }
            let sql = """
                CREATE TABLE records (id TEXT NOT NULL PRIMARY KEY, name TEXT NOT NULL);
                INSERT INTO records (id, name) VALUES ('\(id.uuidString)', 'seed');
                """
            let result = sqlite3_exec(db, sql, nil, nil, nil)
            guard result == SQLITE_OK else {
                throw StorageError.backendError(underlying: "raw recreate failed: \(result)")
            }
        }
        let rows = try await storage.rowStore.query(table: "records")
        #expect(rows.count == 1)
        #expect(rows.first?["id"] == .uuid(id), "records.id must still read back as a typed UUID")
        #expect(rows.first?["name"] == .text("seed"))
        await expectRecordsStillOwnedByOwner(storage)
        await storage.close()
    }

    @Test func sqliteHistoricalForeignDropKeepsOwnerDeclaration() async throws {
        let url = PersistenceScratchDirectory.url("historical-foreign-drop.sqlite")
        let storage = try makeStorage(url)
        try await storage.open(schema: MigrationLayouts.historicalDropLayout())
        try await storage.open(schema: MigrationLayouts.baseLayout())
        let id = UUID()
        _ = try await storage.rowStore.insert(table: "records", values: [
            "id": .uuid(id), "name": .text("seed"),
        ])

        try await storage.open(schema: MigrationLayouts.historicalDropLayout())
        #expect(try await storage.currentSchemaVersion(for: MigrationLayouts.dropKitID) == 2,
                "DropKit's reopen must find its stored version at 2, with no hop pending")
        let rows = try await storage.rowStore.query(table: "records")
        #expect(rows.count == 1, "the historical DROP must leave the table's row in place")
        #expect(rows.first?["id"] == .uuid(id), "records.id must still read back as a typed UUID")
        #expect(rows.first?["name"] == .text("seed"), "records.name must still read back as typed text")
        await expectRegistryHoldsBaseLayout(storage)
        await storage.close()
    }

    @Test func sqliteOwnCommittedDropRemovesDeclarationAndOwner() async throws {
        let url = PersistenceScratchDirectory.url("own-committed-drop.sqlite")
        let storage = try makeStorage(url)
        try await storage.open(schema: Self.emptyProbe)
        try await storage.open(schema: SchemaDeclaration(
            kitID: MigrationLayouts.kitID, version: 1, tables: [MigrationLayouts.baseRecords, MigrationLayouts.sideTable]))
        try await migrateSchema(of: storage, to: SchemaDeclaration(
            kitID: MigrationLayouts.kitID, version: 2, tables: [MigrationLayouts.sideTable],
            migrations: [Migration(fromVersion: 1, toVersion: 2, operations: [.dropTable(name: "records")])]), admission: mintSchemaUpgradeAdmission())
        #expect(try await storage.currentSchemaVersion(for: MigrationLayouts.kitID) == 2)

        do {
            try await storage.migrate(to: SchemaDeclaration(
                kitID: MigrationLayouts.reclaimKitID, version: 1, tables: [MigrationLayouts.changedRecords]))
        } catch {
            Issue.record("the owner's own DropTable must remove its records declaration, so ReclaimKit must be accepted; got \(error)")
        }
        let columns = try rawNames(at: url, MigrationLayouts.recordsColumns)
        #expect(columns == ["id", "name", "ref_id"], "ReclaimKit's layout must be the one on disk (have \(columns))")
        do {
            try await storage.migrate(to: SchemaDeclaration(
                kitID: "MigrateProbe", version: 1, tables: [MigrationLayouts.baseRecords]))
            Issue.record("records must now be owned by ReclaimKit, so the base layout must be refused")
        } catch StorageError.constraintViolation(let detail) {
            #expect(detail.contains("from \(MigrationLayouts.reclaimKitID) and MigrateProbe"),
                    "the refusal must name \(MigrationLayouts.reclaimKitID) as the owner (\(detail))")
        } catch {
            Issue.record("expected a constraintViolation from the owner probe, got \(error)")
        }
        await storage.close()
    }


    @Test func sqliteRedeclaredTableIsRegisteredToOwner() async throws {
        let url = PersistenceScratchDirectory.url("redeclared-table.sqlite")
        let storage = try makeStorage(url)
        try await storage.migrate(to: MigrationLayouts.baseLayout())

        try await migrateSchema(of: storage, to: MigrationLayouts.redeclaredLayout(), admission: mintSchemaUpgradeAdmission())
        #expect(try await storage.currentSchemaVersion(for: MigrationLayouts.kitID) == 3)
        try await expectRedeclaredTypedRead(storage, at: url)
        await expectRedeclaredRegistry(storage)
        await storage.close()
    }

    @Test func sqliteRedeclaredTableKeptWhenLaterHopFails() async throws {
        let url = PersistenceScratchDirectory.url("redeclared-table-failing.sqlite")
        let storage = try makeStorage(url)
        try await storage.migrate(to: MigrationLayouts.baseLayout())

        do {
            try await migrateSchema(of: storage, to: MigrationLayouts.redeclaredFailingLayout(), admission: mintSchemaUpgradeAdmission())
            Issue.record("the 3 to 4 hop must fail")
        } catch StorageError.migrationFailed(let version, _) {
            #expect(version == 4, "the failed hop is the 3 to 4 hop, so the error names version 4 (\(version))")
        } catch {
            Issue.record("expected migrationFailed from the 3 to 4 hop, got \(error)")
        }
        #expect(try await storage.currentSchemaVersion(for: MigrationLayouts.kitID) == 3,
                "the stored version must be the last committed hop's, 3")
        try await expectRedeclaredTypedRead(storage, at: url)
        await expectRedeclaredRegistry(storage)
        await storage.close()
    }
}
