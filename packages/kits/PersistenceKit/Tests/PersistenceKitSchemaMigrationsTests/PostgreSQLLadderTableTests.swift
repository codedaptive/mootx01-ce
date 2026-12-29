import PersistenceKitConformance
import PersistenceKitSQLiteTestSupport
import Foundation
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Testing

struct PostgreSQLLadderTableTests: StorageLayoutLedgerFixtures {
    @Test(.freshPostgreSQLDatabase) func droppedByAMigrationIsFalse() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        let storage = makeLayoutStorage(url)
        try await storage.open(schema: tableExistsTxSchema())
        try await migrateSchema(of: storage, to: tableExistsTxSchema(version: 2, tables: [], migrations: [
            Migration(fromVersion: 1, toVersion: 2, operations: [.dropTable(name: "t")]),
        ]), admission: mintSchemaUpgradeAdmission())
        let dropped = try await storage.tableExists("t")
        #expect(!dropped)
        await storage.close()
    }

    @Test(.freshPostgreSQLDatabase) func presentButUndeclaredTableIsTrue() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        let storage = makeLayoutStorage(url)
        try await storage.open(schema: tableExistsTxSchema(version: 0, tables: []))
        try await migrateSchema(of: storage, to: tableExistsTxSchema(migrations: [
            Migration(fromVersion: 0, toVersion: 1, operations: [
                .custom(sqlite: nil, postgresql: "CREATE TABLE raw_t (id TEXT PRIMARY KEY)"),
            ]),
        ]), admission: mintSchemaUpgradeAdmission())
        let undeclared = try await storage.tableExists("raw_t")
        #expect(undeclared)
        await storage.close()
    }

    @Test(.freshPostgreSQLDatabase) func declaredButDroppedByAnotherKitIsFalse() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        let storage = makeLayoutStorage(url)
        try await storage.open(schema: tableExistsTxSchema())
        try await storage.open(schema: SchemaDeclaration(kitID: "other", version: 0, tables: []))
        try await migrateSchema(of: storage, to: SchemaDeclaration(kitID: "other", version: 1, tables: [], migrations: [
            Migration(fromVersion: 0, toVersion: 1, operations: [.dropTable(name: "t")]),
        ]), admission: mintSchemaUpgradeAdmission())
        let absent = try await storage.tableExists("t")
        #expect(!absent)
        await storage.close()
    }

    @Test(.freshPostgreSQLDatabase) func viewIsFalse() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        let storage = makeLayoutStorage(url)
        try await storage.open(schema: tableExistsTxSchema(version: 0, tables: []))
        try await migrateSchema(of: storage, to: tableExistsTxSchema(migrations: [
            Migration(fromVersion: 0, toVersion: 1, operations: [
                .custom(sqlite: nil, postgresql: "CREATE VIEW v AS SELECT 1 AS x"),
            ]),
        ]), admission: mintSchemaUpgradeAdmission())
        let kinds = try await PostgreSQLTestDatabase.strings(
            "SELECT relkind::text FROM pg_class WHERE relname = 'v'", in: url)
        #expect(kinds == ["v"], "the view must exist for the check to mean anything; relkind \(kinds)")
        let view = try await storage.tableExists("v")
        #expect(!view)
        await storage.close()
    }
    @Test(.freshPostgreSQLDatabase) func legacyTableIsPresentThenDroppedByALaterHop() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        let setup = makeLayoutStorage(url)
        try await setup.open(schema: openExistingLegacySetup(version: 0))
        try await migrateSchema(of: setup, to: openExistingLegacySetup(version: 3), admission: mintSchemaUpgradeAdmission())
        await setup.close()

        let storage = makeLayoutStorage(url)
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
