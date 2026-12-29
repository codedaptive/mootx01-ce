import PersistenceKit
import PersistenceKitPostgreSQLTestSupport
import PersistenceKitSchemaMigrations
import PersistenceKitSQLiteTestSupport
import PersistenceKitSchemaMigrationsTestSupport
import PersistenceKitTestSupport
import Testing

struct SchemaEntryIntegrationTests: StorageLayoutLedgerFixtures {
    @Test(.persistenceScratchDirectory, arguments: [false, true])
    func sqliteHop(wrapped: Bool) async throws {
        let sqlite = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("entry.sqlite"))
        let storage: any Storage = wrapped ? BlockHandleOnlyStorage(wrapping: sqlite) : sqlite
        try await SchemaEntryFixture.checkHop(storage)
    }

    @Test(.freshPostgreSQLDatabase)
    func postgresHop() async throws {
        try await SchemaEntryFixture.checkHop(makeLayoutStorage(try #require(PostgreSQLTestDatabase.url)))
    }

    @Test(.persistenceScratchDirectory, arguments: [false, true])
    func sqliteLayoutHop(wrapped: Bool) async throws {
        let url = PersistenceScratchDirectory.url("entry-layout.sqlite")
        try SQLiteLayoutFixtures.buildOldLayout(at: url, layoutRow: nil, shape: .shortNames)
        let sqlite = try makePlaintextSQLiteStorage(url)
        let storage: any Storage = wrapped ? BlockHandleOnlyStorage(wrapping: sqlite) : sqlite
        let report = try await upgradeStorageLayout(of: storage, admission: mintSchemaUpgradeAdmission())
        #expect(report.fromVersion == 0)
        #expect(report.toVersion == 1)
        #expect(report.archivedRelations.isEmpty)
        await storage.close()
        #expect(try rawStrings(
            "SELECT CAST(version AS TEXT) FROM _storagekit_migrations WHERE kit_id = 'persistence-kit-layout'",
            at: url) == ["1"])
        #expect(try rawStrings(
            "SELECT name FROM pragma_table_info('_storagekit_audit') ORDER BY name",
            at: url) == SQLiteLayoutFixtures.migratedAuditColumns)
    }

    @Test(.freshPostgreSQLDatabase)
    func postgresLayoutHop() async throws {
        let url = try #require(PostgreSQLTestDatabase.url)
        try await buildOldLayout(url)
        let storage: any Storage = makeLayoutStorage(url)
        let report = try await upgradeStorageLayout(of: storage, admission: mintSchemaUpgradeAdmission())
        #expect(report.fromVersion == 0)
        #expect(report.toVersion == 1)
        #expect(report.archivedRelations.isEmpty)
        await storage.close()
        #expect(try await layoutRow(url) == ["1"])
        #expect(try await PostgreSQLTestDatabase.strings("""
            SELECT column_name::text FROM information_schema.columns
            WHERE table_schema = 'moot' AND table_name = '_storagekit_audit' AND column_name = 'reason'
            """, in: url) == ["reason"])
    }
}
