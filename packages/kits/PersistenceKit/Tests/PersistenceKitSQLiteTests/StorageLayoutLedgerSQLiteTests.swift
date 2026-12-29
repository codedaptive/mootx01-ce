import PersistenceKitConformance
import PersistenceKitSQLiteTestSupport
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import Testing

@Suite(.persistenceScratchDirectory)
struct StorageLayoutLedgerSQLiteTests {

    @Test(arguments: [nil, 0] as [Int?], SQLiteLayoutFixtures.OldAuditShape.allCases)
    func openRefusesAnOldLayoutAndChangesNothing(layoutRow: Int?, shape: SQLiteLayoutFixtures.OldAuditShape) async throws {
        let url = PersistenceScratchDirectory.url("old-layout.sqlite")
        try SQLiteLayoutFixtures.buildOldLayout(at: url, layoutRow: layoutRow, shape: shape)
        let storage = try makePlaintextSQLiteStorage(url)
        let mainBefore = try mainFileBytes(url)
        let walBefore = try walFileBytes(url)
        let error = await thrownStorageError { try await storage.open(schema: SQLiteLayoutFixtures.kitK) }
        #expect(error == .storageLayoutRequiresMigration(storedVersion: 0, currentVersion: 1))
        #expect(error.map(String.init(describing:)) == "storage layout requires migration: persistence-kit-layout at 0, current 1; run mootx01 upgrade")
        #expect(try mainFileBytes(url) == mainBefore)
        #expect(try walFileBytes(url) == walBefore)
        await storage.close()
    }

    @Test(arguments: [nil, 0] as [Int?], SQLiteLayoutFixtures.OldAuditShape.allCases)
    func openExistingRefusesAnOldLayoutAndChangesNothing(layoutRow: Int?, shape: SQLiteLayoutFixtures.OldAuditShape) async throws {
        let url = PersistenceScratchDirectory.url("old-layout.sqlite")
        try SQLiteLayoutFixtures.buildOldLayout(at: url, layoutRow: layoutRow, shape: shape)
        let storage = try makePlaintextSQLiteStorage(url)
        let mainBefore = try mainFileBytes(url)
        let walBefore = try walFileBytes(url)
        let error = await thrownStorageError { try await storage.openExisting(schema: SQLiteLayoutFixtures.kitK) }
        #expect(error == .storageLayoutRequiresMigration(storedVersion: 0, currentVersion: 1))
        #expect(try mainFileBytes(url) == mainBefore)
        #expect(try walFileBytes(url) == walBefore)
        await storage.close()
    }

    @Test(arguments: [nil, 0] as [Int?], SQLiteLayoutFixtures.OldAuditShape.allCases)
    func migrateRefusesAnOldLayoutAndChangesNothing(layoutRow: Int?, shape: SQLiteLayoutFixtures.OldAuditShape) async throws {
        let url = PersistenceScratchDirectory.url("old-layout.sqlite")
        try SQLiteLayoutFixtures.buildOldLayout(at: url, layoutRow: layoutRow, shape: shape)
        let storage = try makePlaintextSQLiteStorage(url)
        let mainBefore = try mainFileBytes(url)
        let walBefore = try walFileBytes(url)
        let error = await thrownStorageError { try await storage.migrate(to: SQLiteLayoutFixtures.kitK) }
        #expect(error == .storageLayoutRequiresMigration(storedVersion: 0, currentVersion: 1))
        #expect(try mainFileBytes(url) == mainBefore)
        #expect(try walFileBytes(url) == walBefore)
        await storage.close()
    }

    @Test(arguments: [nil, 0] as [Int?], SQLiteLayoutFixtures.OldAuditShape.allCases)
    func attachOldLayoutWithoutWriting(layoutRow: Int?, shape: SQLiteLayoutFixtures.OldAuditShape) async throws {
        let url = PersistenceScratchDirectory.url("old-layout.sqlite")
        try SQLiteLayoutFixtures.buildOldLayout(at: url, layoutRow: layoutRow, shape: shape)
        try executeRawFixtureSQL("""
            CREATE TABLE k_items (id TEXT NOT NULL PRIMARY KEY, flags INTEGER NOT NULL DEFAULT 0);
            INSERT INTO k_items VALUES ('seed', 5);
            """, at: url)
        let storage = try makePlaintextSQLiteStorage(url)
        let mainBefore = try mainFileBytes(url)
        let walBefore = try walFileBytes(url)
        try await storage.openExistingForUpgrade(schema: SchemaDeclaration(kitID: "k", version: 1, tables: [
            TableDeclaration(name: "k_items", columns: [.text("id"), .bitmap("flags")], primaryKey: ["id"])
        ]))
        let rows = try await storage.rowStore.query(table: "k_items", where: nil, orderBy: [], limit: nil, offset: nil)
        #expect(rows.count == 1)
        #expect(rows.first?["flags"] == .bitmap(5))
        #expect(try await storage.currentSchemaVersion(for: "k") == 1)
        #expect(try mainFileBytes(url) == mainBefore)
        #expect(try walFileBytes(url) == walBefore)
        await storage.close()
        #expect(try rawStrings(
            "SELECT version FROM _storagekit_migrations WHERE kit_id = 'persistence-kit-layout'",
            at: url) == (layoutRow == nil ? [] : ["0"]))
    }

    @Test(arguments: [nil, 0] as [Int?], SQLiteLayoutFixtures.OldAuditShape.allCases)
    func attachRefusesFrozenSchemaWithoutWriting(layoutRow: Int?, shape: SQLiteLayoutFixtures.OldAuditShape) async throws {
        let url = PersistenceScratchDirectory.url("old-layout.sqlite")
        try SQLiteLayoutFixtures.buildOldLayout(at: url, layoutRow: layoutRow, shape: shape)
        let storage = try makePlaintextSQLiteStorage(url)
        let mainBefore = try mainFileBytes(url)
        let walBefore = try walFileBytes(url)
        let error = await thrownStorageError {
            try await storage.openExistingForUpgrade(schema: SchemaDeclaration(kitID: "k", version: 2, tables: []))
        }
        #expect(error == .frozenSchemaRequiresMigration(kitID: "k", storedVersion: 1, declaredVersion: 2))
        #expect(try mainFileBytes(url) == mainBefore)
        #expect(try walFileBytes(url) == walBefore)
        await storage.close()
    }

    @Test func attachRefusesMissingLedgerWithoutWriting() async throws {
        let url = PersistenceScratchDirectory.url("missing-ledger.sqlite")
        try executeRawFixtureSQL("CREATE TABLE unrelated(id INTEGER)", at: url)
        let storage = try makePlaintextSQLiteStorage(url)
        let mainBefore = try mainFileBytes(url)
        let walBefore = try walFileBytes(url)
        let error = await thrownStorageError { try await storage.openExistingForUpgrade(schema: SQLiteLayoutFixtures.kitK) }
        #expect(error == .frozenSchemaRequiresMigration(kitID: "k", storedVersion: 0, declaredVersion: 1))
        #expect(try mainFileBytes(url) == mainBefore)
        #expect(try walFileBytes(url) == walBefore)
        await storage.close()
    }

    @Test func migrateOnAnEmptyStoreStampsTheLayout() async throws {
        let url = PersistenceScratchDirectory.url("new-layout.sqlite")
        let storage = try makePlaintextSQLiteStorage(url)
        try await storage.migrate(to: SQLiteLayoutFixtures.kitK)
        await storage.close()
        #expect(try rawStrings(
            "SELECT CAST(version AS TEXT) FROM _storagekit_migrations WHERE kit_id = 'persistence-kit-layout'",
            at: url) == ["1"])
    }

    @Test func openOnAnEmptyStoreStampsTheLayout() async throws {
        let url = PersistenceScratchDirectory.url("new.sqlite")
        let storage = try makePlaintextSQLiteStorage(url)
        try await storage.open(schema: SQLiteLayoutFixtures.kitK)
        await storage.close()
        #expect(try rawStrings("SELECT version FROM _storagekit_migrations WHERE kit_id = 'persistence-kit-layout'", at: url) == ["1"])
    }

    @Test func sqliteFrozenKitCurrentReopenAndSecondKit() async throws {
        let url = PersistenceScratchDirectory.url("firewall.sqlite")
        try await checkSchemaFirewall(makePlaintextSQLiteStorage(url)) {
            try [mainFileBytes(url), walFileBytes(url)]
        }
    }
}
