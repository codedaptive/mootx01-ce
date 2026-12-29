import PersistenceKit
import PersistenceKitPostgreSQLTestSupport
import PersistenceKitSQLiteTestSupport
import PersistenceKitSchemaMigrations
import PersistenceKitSchemaMigrationsTestSupport
import PersistenceKitTestSupport
import Testing

struct MigrateSchemaCreatesTests: StorageLayoutLedgerFixtures {
    enum Scenario: CaseIterable { case newKit, tableWithoutRow, current }

    @Test(.persistenceScratchDirectory, arguments: SchemaEntryFixture.Entry.allCases)
    func sqliteNoCreation(_ entry: SchemaEntryFixture.Entry) async throws {
        let url = PersistenceScratchDirectory.url("no-creation.sqlite")
        let storage = try makePlaintextSQLiteStorage(url)
        try await entry.checkNoCreation(on: storage)
        await storage.close()
        #expect(try rawStrings("""
            SELECT name FROM sqlite_master WHERE name IN ('entry_rows', 'entry_rows_index', 'entry_base_index')
            """, at: url).isEmpty)
    }

    @Test(.freshPostgreSQLDatabase, arguments: SchemaEntryFixture.Entry.allCases)
    func postgresNoCreation(_ entry: SchemaEntryFixture.Entry) async throws {
        let url = try #require(PostgreSQLTestDatabase.url)
        let storage = makeLayoutStorage(url)
        try await entry.checkNoCreation(on: storage)
        await storage.close()
        #expect(try await PostgreSQLTestDatabase.strings("""
            SELECT indexname FROM pg_indexes WHERE schemaname = 'moot'
            AND indexname IN ('entry_rows_index', 'entry_base_index')
            UNION ALL SELECT 'entry_rows' WHERE to_regclass('moot.entry_rows') IS NOT NULL
            """, in: url).isEmpty)
    }

    @Test(.persistenceScratchDirectory, arguments: Scenario.allCases)
    func sqlite(_ scenario: Scenario) async throws {
        try await check(scenario, on: makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("create.sqlite")))
    }

    @Test(.freshPostgreSQLDatabase, arguments: Scenario.allCases)
    func postgres(_ scenario: Scenario) async throws {
        try await check(scenario, on: makeLayoutStorage(try #require(PostgreSQLTestDatabase.url)))
    }

    private func check(_ scenario: Scenario, on storage: any Storage) async throws {
        let initial: SchemaDeclaration = switch scenario {
        case .newKit: Self.kitK
        case .tableWithoutRow: SchemaDeclaration(kitID: "k", version: 1, tables: [SchemaEntryFixture.added])
        case .current: SchemaEntryFixture.initial
        }
        try await storage.open(schema: initial)
        let target = SchemaDeclaration(kitID: "EntryKit", version: 1, tables: [SchemaEntryFixture.added], migrations: [
            Migration(fromVersion: 0, toVersion: 1, operations: [.dropTable(name: "entry_rows")])
        ])
        if scenario == .tableWithoutRow {
            await #expect(throws: StorageError.frozenSchemaRequiresMigration(kitID: "EntryKit", storedVersion: 0, declaredVersion: 1)) {
                try await migrateSchema(of: storage, to: target, admission: mintSchemaUpgradeAdmission())
            }
            #expect(try await storage.schemaLedgerVersion(for: "EntryKit") == .version(0))
        } else {
            try await migrateSchema(of: storage, to: target, admission: mintSchemaUpgradeAdmission())
            #expect(try await storage.currentSchemaVersion(for: "EntryKit") == 1)
        }
        if scenario == .current {
            #expect(try await !storage.tableExists("entry_rows"))
        } else {
            #expect(try await storage.tableExists("entry_rows"))
            #expect(try await storage.currentSchemaVersion(for: "k") == 1)
        }
        await storage.close()
    }
}
