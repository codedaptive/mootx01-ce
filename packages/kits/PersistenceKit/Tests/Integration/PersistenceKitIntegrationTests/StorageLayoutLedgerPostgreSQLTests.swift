import PersistenceKitConformance
@testable import PersistenceKitSchemaMigrations
import Foundation
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Testing

struct StorageLayoutLedgerPostgreSQLTests: StorageLayoutLedgerFixtures {

    @Test(.freshPostgreSQLDatabase) func upgradeStorageLayoutBringsAnOldLayoutCurrent() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await buildOldLayout(url)
        let storage = makeLayoutStorage(url)
        _ = try await upgradeStorageLayout(of: storage, admission: mintSchemaUpgradeAdmission())
        await storage.close()

        #expect(try await layoutRow(url) == ["1"])
        #expect(try await PostgreSQLTestDatabase.strings("""
            SELECT column_name::text FROM information_schema.columns
            WHERE table_schema = 'moot' AND table_name = '_storagekit_audit'
            AND column_name IN ('reason', 'physical_time', 'logical_count', 'node_id') ORDER BY 1
            """, in: url) == ["logical_count", "node_id", "physical_time", "reason"])
    }

    @Test(.freshPostgreSQLDatabase) func upgradeStorageLayoutOfAPackedLayoutStampsTheLayout() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await PostgreSQLAuditLayoutIntegrationTests().createPackedLayoutTable(url, withReason: false)
        let storage = makeLayoutStorage(url)
        do {
            _ = try await upgradeStorageLayout(of: storage, admission: mintSchemaUpgradeAdmission())
        } catch {
            await storage.close()
            throw error
        }
        await storage.close()

        #expect(try await layoutRow(url) == ["1"])
    }

    @Test(.freshPostgreSQLDatabase) func openExistingAcceptsAMigratedLayoutWithoutWriting() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await buildOldLayout(url)
        let migrator = makeLayoutStorage(url)
        _ = try await upgradeStorageLayout(of: migrator, admission: mintSchemaUpgradeAdmission())
        try await migrator.migrate(to: Self.kitK)
        await migrator.close()

        let reader = makeLayoutStorage(url)
        let metaBefore = try await metaRows(url)
        let tablesBefore = try await tableList(url)
        let error = await thrownStorageError { try await reader.openExisting(schema: Self.kitK) }
        #expect(error == nil)
        #expect(try await metaRows(url) == metaBefore)
        #expect(try await tableList(url) == tablesBefore)
        await reader.close()
    }

    @Test(.freshPostgreSQLDatabase) func oldEstateUpgradedThenBlobPutAndGetSucceed() async throws {
        let url = try #require(PostgreSQLTestDatabase.url)
        try await buildOldLayout(url)
        _ = try await PostgreSQLTestDatabase.strings("DROP TABLE moot._storagekit_blobs", in: url)
        let storage = makeLayoutStorage(url)
        _ = try await upgradeStorageLayout(of: storage, admission: mintSchemaUpgradeAdmission())
        #expect(try await tableList(url).contains("moot._storagekit_blobs"))
        let bytes = Data([0, 17, 255])
        try await storage.blobStore.put(key: "upgrade", bytes: bytes)
        #expect(try await storage.blobStore.get(key: "upgrade") == bytes)
        await storage.close()
    }

    #if DEBUG
    @Test(.freshPostgreSQLDatabase) func currentStoreRunsNoStep() async throws {
        let storage = makeLayoutStorage(try #require(PostgreSQLTestDatabase.url))
        try await storage.open(schema: Self.kitK)
        let trace = SQLStatementRecorder()
        _ = try await SQLStatementRecorder.$current.withValue(trace) {
            try await upgradeStorageLayout(of: storage, admission: mintSchemaUpgradeAdmission())
        }
        #expect(trace.recorded == ["""
            SELECT value FROM moot._storagekit_meta WHERE key = $1 AND EXISTS (
                SELECT 1 FROM pg_catalog.pg_class WHERE oid = 'moot._storagekit_meta'::regclass AND relkind IN ('r', 'p'))
            """])
        await storage.close()
    }
    #endif

    @Test(.freshPostgreSQLDatabase, arguments: KitAdmissionCase.rows)
    func openExistingAndKitAdmission(_ scenario: KitAdmissionCase, migrate: Bool) async throws {
        let storage = makeLayoutStorage(try #require(PostgreSQLTestDatabase.url))
        try await scenario.check(storage, migrate: migrate)
        await storage.close()
    }

    @Test(.freshPostgreSQLDatabase) func createRefusesEstateIDSchemaBeforeWritingTables() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        _ = try await PostgreSQLTestDatabase.strings("CREATE SCHEMA pk_0123456789abcdef0123456789abcdef", in: url)
        _ = try await PostgreSQLTestDatabase.strings("CREATE TABLE pk_0123456789abcdef0123456789abcdef.items(id INT)", in: url)
        let before = try await tableList(url)
        let storage = makeLayoutStorage(url)
        let error = await thrownStorageError { try await storage.open(schema: Self.kitK) }
        await storage.close()
        #expect(error == .storageLayoutRequiresMigration(storedVersion: 0, currentVersion: 1))
        #expect(try await tableList(url) == before)
    }

    @Test(.freshPostgreSQLDatabase, arguments: [false, true])
    func upgradeStorageLayoutLeavesEmptyEstateNew(hasRelation: Bool) async throws {
        let url = try #require(PostgreSQLTestDatabase.url)
        let schema = "pk_0123456789abcdef0123456789abcdef"
        _ = try await PostgreSQLTestDatabase.strings("CREATE SCHEMA \(schema)", in: url)
        let storage = makeLayoutStorage(url)
        if hasRelation {
            _ = try await PostgreSQLTestDatabase.strings("CREATE TABLE \(schema).items(id INT)", in: url)
        }
        let report = try await upgradeStorageLayout(of: storage, admission: mintSchemaUpgradeAdmission())
        #expect(report.archivedRelations.map(\.sourceName) == (hasRelation ? ["items"] : []))
        #expect(try await storage.hasNoTables())
        try await storage.open(schema: Self.kitK)
        #expect(try await layoutRow(url) == ["1"])
        await storage.close()
    }

    @Test(.freshPostgreSQLDatabase) func openExistingRefusesAnOldLayoutAndChangesNothing() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await buildOldLayout(url)
        let storage = makeLayoutStorage(url)
        let metaBefore = try await metaRows(url)
        let tablesBefore = try await tableList(url)
        let error = await thrownStorageError { try await storage.openExisting(schema: Self.kitK) }
        #expect(error == .storageLayoutRequiresMigration(storedVersion: 0, currentVersion: 1))
        #expect(try await metaRows(url) == metaBefore)
        #expect(try await tableList(url) == tablesBefore)
        await storage.close()
    }

    @Test(.freshPostgreSQLDatabase) func migrateRefusesAnOldLayoutAndChangesNothing() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await buildOldLayout(url)
        let storage = makeLayoutStorage(url)
        let metaBefore = try await metaRows(url)
        let tablesBefore = try await tableList(url)
        let error = await thrownStorageError { try await storage.migrate(to: Self.kitK) }
        #expect(error == .storageLayoutRequiresMigration(storedVersion: 0, currentVersion: 1))
        #expect(try await metaRows(url) == metaBefore)
        #expect(try await tableList(url) == tablesBefore)
        await storage.close()
    }

    @Test(.freshPostgreSQLDatabase) func migrateOnAnEmptyStoreStampsTheLayout() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        let storage = makeLayoutStorage(url)
        try await storage.migrate(to: Self.kitK)
        await storage.close()
        #expect(try await layoutRow(url) == ["1"])
    }

    @Test(.freshPostgreSQLDatabase) func postgresFrozenKitCurrentReopenAndSecondKit() async throws {
        let url = try #require(PostgreSQLTestDatabase.url)
        try await checkSchemaFirewall(makeLayoutStorage(url)) { try await layoutSnapshot(url) }
    }
}
