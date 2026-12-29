@testable import PersistenceKitSchemaMigrationsTestSupport
import PersistenceKitConformance
import PersistenceKitSchemaMigrations
import PersistenceKitSQLiteTestSupport
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import Testing

@Suite(.persistenceScratchDirectory)
struct StorageLayoutLedgerSQLiteTests {

    @Test func upgradeStorageLayoutIsANoOpOnACurrentStore() async throws {
        let url = PersistenceScratchDirectory.url("current-layout.sqlite")
        try SQLiteLayoutFixtures.buildOldLayout(at: url, layoutRow: nil, shape: .shortNames)
        let storage = try makePlaintextSQLiteStorage(url)
        _ = try await upgradeStorageLayout(of: storage, admission: mintSchemaUpgradeAdmission())
        await storage.close()

        let reopened = try makePlaintextSQLiteStorage(url)
        let mainBefore = try mainFileBytes(url)
        let walBefore = try walFileBytes(url)
        _ = try await upgradeStorageLayout(of: reopened, admission: mintSchemaUpgradeAdmission())
        #expect(try mainFileBytes(url) == mainBefore)
        #expect(try walFileBytes(url) == walBefore)
        await reopened.close()
        #expect(try rawStrings(
            "SELECT CAST(version AS TEXT) FROM _storagekit_migrations WHERE kit_id = 'persistence-kit-layout'",
            at: url) == ["1"])
    }

    @Test(arguments: SQLiteLayoutFixtures.OldAuditShape.allCases)
    func upgradeStorageLayoutBringsAnOldLayoutCurrent(shape: SQLiteLayoutFixtures.OldAuditShape) async throws {
        let url = PersistenceScratchDirectory.url("old-layout.sqlite")
        try SQLiteLayoutFixtures.buildOldLayout(at: url, layoutRow: nil, shape: shape)
        let storage = try makePlaintextSQLiteStorage(url)
        let admission = mintSchemaUpgradeAdmission()
        _ = try await repairAuditChronology(of: storage, admission: admission, now: AuditRepairFixtures.fixedRepairNow)
        let report = try await upgradeStorageLayout(of: storage, admission: admission)
        #expect(report.fromVersion == 0 && report.toVersion == 1 && report.archivedRelations.isEmpty)
        await storage.close()

        #expect(try rawStrings(
            "SELECT CAST(version AS TEXT) FROM _storagekit_migrations WHERE kit_id = 'persistence-kit-layout'",
            at: url) == ["1"])
        #expect(try rawStrings(
            "SELECT name FROM pragma_table_info('_storagekit_audit') ORDER BY name",
            at: url) == SQLiteLayoutFixtures.migratedAuditColumns)
        #expect(try rawStrings("SELECT DISTINCT typeof(applied_at) FROM _storagekit_migrations", at: url) == ["text"])
        #expect(try rawStrings("""
            SELECT CAST(COUNT(*) AS TEXT) FROM _storagekit_migrations WHERE applied_at NOT GLOB
            '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]T[0-9][0-9]:[0-9][0-9]:[0-9][0-9].[0-9][0-9][0-9]Z'
            """, at: url) == ["0"])
    }

    @Test func openExistingAcceptsAMigratedLayoutWithoutWriting() async throws {
        let url = PersistenceScratchDirectory.url("old-layout.sqlite")
        try SQLiteLayoutFixtures.buildOldLayout(at: url, layoutRow: nil, shape: .shortNames)
        let migrator = try makePlaintextSQLiteStorage(url)
        _ = try await upgradeStorageLayout(of: migrator, admission: mintSchemaUpgradeAdmission())
        try await migrator.migrate(to: SQLiteLayoutFixtures.kitK)
        await migrator.close()

        let reader = try makePlaintextSQLiteStorage(url)
        let mainBefore = try mainFileBytes(url)
        let walBefore = try walFileBytes(url)
        try await reader.openExisting(schema: SQLiteLayoutFixtures.kitK)
        #expect(try mainFileBytes(url) == mainBefore)
        #expect(try walFileBytes(url) == walBefore)
        await reader.close()
    }

    @Test(arguments: ["open", "migrate", "upgrade"])
    func refusesUnrelatedTablesWithoutWriting(operation: String) async throws {
        let url = PersistenceScratchDirectory.url("unrelated.sqlite")
        try executeRawFixtureSQL("CREATE TABLE unrelated(id INTEGER); INSERT INTO unrelated VALUES (7)", at: url)
        let storage = try makePlaintextSQLiteStorage(url)
        let main = try mainFileBytes(url)
        let wal = try walFileBytes(url)
        let error = await #expect(throws: StorageError.self) {
            switch operation {
            case "open": try await storage.open(schema: SQLiteLayoutFixtures.kitK)
            case "migrate": try await storage.migrate(to: SQLiteLayoutFixtures.kitK)
            default: _ = try await upgradeStorageLayout(of: storage, admission: mintSchemaUpgradeAdmission())
            }
        }
        #expect(error == .notAPersistenceKitStore(location: url.path))
        #expect(error?.description == "not a PersistenceKit store: \(url.path) holds tables but no PersistenceKit schema ledger and no _storagekit_audit table; nothing was written")
        #expect(try mainFileBytes(url) == main)
        #expect(try walFileBytes(url) == wal)
        #expect(try rawStrings(catalogSQL, at: url) == ["table:unrelated"])
        await storage.close()
    }

    @Test func preLedgerAuditRequiresUpgrade() async throws {
        let url = PersistenceScratchDirectory.url("pre-ledger.sqlite")
        try executeRawFixtureSQL(SQLiteLayoutFixtures.oldAuditTable(.shortNames), at: url)
        let storage = try makePlaintextSQLiteStorage(url)
        let before = try rawStrings(catalogSQL, at: url)
        await #expect(throws: StorageError.storageLayoutRequiresMigration(storedVersion: 0, currentVersion: 1)) {
            try await storage.open(schema: SQLiteLayoutFixtures.kitK)
        }
        #expect(try rawStrings(catalogSQL, at: url) == before)
        _ = try await upgradeStorageLayout(of: storage, admission: mintSchemaUpgradeAdmission())
        await storage.close()
        #expect(try rawStrings("SELECT version FROM _storagekit_migrations WHERE kit_id = 'persistence-kit-layout'", at: url) == ["1"])
    }

    @Test(arguments: [false, true])
    func secondUpgradeCommitsNoChanges(integerZero: Bool) async throws {
        let url = PersistenceScratchDirectory.url("observer.sqlite")
        try SQLiteLayoutFixtures.buildOldLayout(at: url, layoutRow: nil, shape: .shortNames)
        if integerZero {
            try executeRawFixtureSQL("UPDATE _storagekit_migrations SET applied_at = 0 WHERE kit_id = 'k'", at: url)
        }
        let storage = try makePlaintextSQLiteStorage(url)
        let observer = try AuditRepairFixtures.openRawFixture(url)
        defer { sqlite3_close(observer) }
        let before = try layoutSnapshot(observer, at: url)
        _ = try await upgradeStorageLayout(of: storage, admission: mintSchemaUpgradeAdmission())
        #expect(try rawStrings("SELECT version FROM _storagekit_migrations WHERE kit_id = 'persistence-kit-layout'", at: url) == ["1"])
        let first = try layoutSnapshot(observer, at: url)
        #expect(first != before)
        _ = try await upgradeStorageLayout(of: storage, admission: mintSchemaUpgradeAdmission())
        #expect(try layoutSnapshot(observer, at: url) == first)
        await storage.close()
    }

    @Test func oldEstateUpgradedThenBlobPutAndGetSucceed() async throws {
        let url = PersistenceScratchDirectory.url("legacy-blob.sqlite")
        try SQLiteLayoutFixtures.buildOldLayout(at: url, layoutRow: nil, shape: .shortNames)
        let storage = try makePlaintextSQLiteStorage(url)
        let probe = "SELECT name FROM sqlite_master WHERE type = 'table' AND name = '_storagekit_blobs'"
        #expect(try rawStrings(probe, at: url).isEmpty)
        _ = try await upgradeStorageLayout(of: storage, admission: mintSchemaUpgradeAdmission())
        #expect(try rawStrings(probe, at: url) == ["_storagekit_blobs"])
        let bytes = Data([0, 17, 255])
        try await storage.blobStore.put(key: "upgrade", bytes: bytes)
        #expect(try await storage.blobStore.get(key: "upgrade") == bytes)
        await storage.close()
    }

    #if DEBUG
    @Test func currentStoreRunsNoStep() async throws {
        let storage = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("trace.sqlite"))
        try await storage.open(schema: SQLiteLayoutFixtures.kitK)
        let admission = mintSchemaUpgradeAdmission()
        let read = """
            SELECT version FROM main._storagekit_migrations WHERE kit_id = 'persistence-kit-layout' AND EXISTS (
                SELECT 1 FROM main.sqlite_master WHERE type = 'table' AND name = '_storagekit_migrations' COLLATE NOCASE)
            """
        let trace = try await storage.backend.connection.recordStatements()
        _ = try await upgradeStorageLayout(of: storage, admission: admission)
        #expect(trace.recorded == [read])
        _ = try await repairAuditChronology(of: storage, admission: admission, now: AuditRepairFixtures.fixedRepairNow)
        #expect(trace.recorded == [read, read])
        await storage.close()
    }
    #endif

    @Test(arguments: KitAdmissionCase.rows)
    func openExistingAndKitAdmission(_ scenario: KitAdmissionCase, migrate: Bool) async throws {
        let storage = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("kit.sqlite"))
        try await scenario.check(storage, migrate: migrate)
        await storage.close()
    }
}
