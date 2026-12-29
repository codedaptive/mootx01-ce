import PersistenceKitConformance
import Foundation
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite
import PersistenceKitSQLiteTestSupport
import PersistenceKitTestSupport
import Testing

@Suite(.persistenceScratchDirectory)
struct SQLiteLadderTableTests {
    @Test func droppedByAMigrationIsFalse() async throws {
        let storage = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("estate.sqlite"))
        try await storage.open(schema: tableExistsTxSchema())
        try await migrateSchema(of: storage, to: tableExistsTxSchema(version: 2, tables: [], migrations: [
            Migration(fromVersion: 1, toVersion: 2, operations: [.dropTable(name: "t")]),
        ]), admission: mintSchemaUpgradeAdmission())
        let dropped = try await storage.tableExists("t")
        #expect(!dropped)
        await storage.close()
    }

    @Test func presentButUndeclaredTableIsTrue() async throws {
        let storage = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("estate.sqlite"))
        try await storage.open(schema: tableExistsTxSchema(version: 0, tables: []))
        try await migrateSchema(of: storage, to: tableExistsTxSchema(migrations: [
            Migration(fromVersion: 0, toVersion: 1, operations: [
                .custom(sqlite: "CREATE TABLE raw_t (id TEXT PRIMARY KEY)", postgresql: nil),
            ]),
        ]), admission: mintSchemaUpgradeAdmission())
        let undeclared = try await storage.tableExists("raw_t")
        #expect(undeclared)
        await storage.close()
    }

    @Test func declaredButDroppedByAnotherKitIsFalse() async throws {
        let storage = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("estate.sqlite"))
        try await storage.open(schema: tableExistsTxSchema())
        try await storage.open(schema: SchemaDeclaration(kitID: "other", version: 0, tables: []))
        try await migrateSchema(of: storage, to: SchemaDeclaration(kitID: "other", version: 1, tables: [], migrations: [
            Migration(fromVersion: 0, toVersion: 1, operations: [.dropTable(name: "t")]),
        ]), admission: mintSchemaUpgradeAdmission())
        let absent = try await storage.tableExists("t")
        #expect(!absent)
        await storage.close()
    }

    @Test func viewIsFalse() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        let storage = try makePlaintextSQLiteStorage(url)
        try await storage.open(schema: tableExistsTxSchema(version: 0, tables: []))
        try await migrateSchema(of: storage, to: tableExistsTxSchema(migrations: [
            Migration(fromVersion: 0, toVersion: 1, operations: [
                .custom(sqlite: "CREATE VIEW v AS SELECT 1 AS x", postgresql: nil),
            ]),
        ]), admission: mintSchemaUpgradeAdmission())
        let kind = try catalogType(named: "v", at: url)
        #expect(kind == "view", "the view must exist for the check to mean anything; catalog type \(kind ?? "none")")
        let view = try await storage.tableExists("v")
        #expect(!view)
        await storage.close()
    }

    @Test func tempTableIsNotSeenInMain() async throws {
        let storage = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("estate.sqlite"))
        try await storage.open(schema: tableExistsTxSchema(version: 0, tables: []))
        try await migrateSchema(of: storage, to: tableExistsTxSchema(tables: [], migrations: [
            Migration(fromVersion: 0, toVersion: 1, operations: [
                .custom(sqlite: "CREATE TEMP TABLE s (id TEXT PRIMARY KEY)", postgresql: nil),
            ]),
        ]), admission: mintSchemaUpgradeAdmission())
        let temp = try await storage.tableExists("s")
        #expect(!temp)
        await storage.close()
    }
    @Test func legacyTableIsPresentThenDroppedByALaterHop() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        let setup = try makePlaintextSQLiteStorage(url)
        try await setup.open(schema: openExistingLegacySetup(version: 0))
        try await migrateSchema(of: setup, to: openExistingLegacySetup(version: 3), admission: mintSchemaUpgradeAdmission())
        await setup.close()

        let storage = try makePlaintextSQLiteStorage(url)
        try await storage.openExisting(schema: openExistingLegacySchema(version: 3))
        let present = try await storage.tableExists("legacy")
        #expect(present)

        try await migrateSchema(of: storage, to: SchemaDeclaration(kitID: "legacy", version: 4, tables: [], migrations: [
            Migration(fromVersion: 3, toVersion: 4, operations: [.dropTable(name: "legacy")]),
        ]), admission: mintSchemaUpgradeAdmission())
        let dropped = try await storage.tableExists("legacy")
        #expect(!dropped)
        await storage.close()
    }
}
