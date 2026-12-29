import PersistenceKit
import PersistenceKitPostgreSQLTestSupport
import PersistenceKitSQLiteTestSupport
import PersistenceKitSchemaMigrations
import PersistenceKitSchemaMigrationsTestSupport
import PersistenceKitTestSupport
import Testing

struct SchemaLadderGateTests: StorageLayoutLedgerFixtures {
    @Test(.persistenceScratchDirectory) func sqliteCreationRequiresAdmission() async throws {
        try await checkCreation(makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("empty.sqlite")))
    }

    @Test(.freshPostgreSQLDatabase) func postgresCreationRequiresAdmission() async throws {
        try await checkCreation(makeLayoutStorage(try #require(PostgreSQLTestDatabase.url)))
    }

    private func checkCreation(_ storage: any Storage) async throws {
        await #expect(throws: SchemaUpgradeNotAdmitted.self) {
            try await migrateSchema(of: storage, to: SchemaEntryFixture.target, admission: nil)
        }
        #expect(try await storage.hasNoTables())
        try await migrateSchema(of: storage, to: SchemaEntryFixture.target, admission: mintSchemaUpgradeAdmission())
        #expect(try await storage.currentSchemaVersion(for: "EntryKit") == 2)
        #expect(try await storage.tableExists("entry_rows"))
        #expect(try await storage.schemaLedgerVersion(for: "persistence-kit-layout") == .version(1))
        await storage.close()
    }
}
