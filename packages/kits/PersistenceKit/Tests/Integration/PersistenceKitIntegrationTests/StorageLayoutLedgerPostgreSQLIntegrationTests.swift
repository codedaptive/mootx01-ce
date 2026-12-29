import PersistenceKitSchemaMigrations
import Foundation
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Testing

struct StorageLayoutLedgerPostgreSQLIntegrationTests: StorageLayoutLedgerFixtures {

    @Test(.freshPostgreSQLDatabase, arguments: [false, true])
    func openRefusesAnOldLayoutAndChangesNothing(zeroVersion: Bool) async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await buildOldLayout(url)
        if zeroVersion {
            _ = try await PostgreSQLTestDatabase.strings(
                "INSERT INTO moot._storagekit_meta VALUES ('schema_version:persistence-kit-layout', '0')", in: url)
        }
        let storage = makeLayoutStorage(url)
        let metaBefore = try await metaRows(url)
        let tablesBefore = try await tableList(url)
        let error = await thrownStorageError { try await storage.open(schema: Self.kitK) }
        #expect(error == .storageLayoutRequiresMigration(storedVersion: 0, currentVersion: 1))
        #expect(try await metaRows(url) == metaBefore)
        #expect(try await tableList(url) == tablesBefore)
        await storage.close()
    }

    @Test(.freshPostgreSQLDatabase, arguments: [false, true], ["existing", "migrate"])
    func oldLayoutRefusalsAreTyped(zeroVersion: Bool, operation: String) async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await buildOldLayout(url)
        if zeroVersion {
            _ = try await PostgreSQLTestDatabase.strings(
                "INSERT INTO moot._storagekit_meta VALUES ('schema_version:persistence-kit-layout', '0')", in: url)
        }
        let storage = makeLayoutStorage(url)
        let before = try await layoutSnapshot(url)
        let error = await thrownStorageError {
            if operation == "existing" {
                try await storage.openExisting(schema: Self.kitK)
            } else {
                try await storage.migrate(to: Self.kitK)
            }
        }
        #expect(error == .storageLayoutRequiresMigration(storedVersion: 0, currentVersion: 1))
        #expect(try await layoutSnapshot(url) == before)
        await storage.close()
    }

    @Test(.freshPostgreSQLDatabase, arguments: [false, true])
    func attachOldLayoutWithoutWriting(zeroVersion: Bool) async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await buildOldLayout(url)
        if zeroVersion {
            _ = try await PostgreSQLTestDatabase.strings(
                "INSERT INTO moot._storagekit_meta VALUES ('schema_version:persistence-kit-layout', '0')", in: url)
        }
        _ = try await PostgreSQLTestDatabase.strings(
            "CREATE TABLE moot.k_items (id TEXT NOT NULL PRIMARY KEY, flags BIGINT NOT NULL DEFAULT 0)", in: url)
        _ = try await PostgreSQLTestDatabase.strings("INSERT INTO moot.k_items VALUES ('seed', 5)", in: url)
        let storage = makeLayoutStorage(url)
        let before = try await layoutSnapshot(url)
        let error = await thrownStorageError {
            try await storage.openExistingForUpgrade(schema: SchemaDeclaration(kitID: "k", version: 1, tables: [
                TableDeclaration(name: "k_items", columns: [.text("id"), .bitmap("flags")], primaryKey: ["id"])
            ]))
        }
        try #require(error == nil)
        let rows = try await storage.rowStore.query(table: "k_items", where: nil, orderBy: [], limit: nil, offset: nil)
        #expect(rows.count == 1)
        #expect(rows.first?["flags"] == .bitmap(5))
        #expect(try await storage.currentSchemaVersion(for: "k") == 1)
        #expect(try await layoutRow(url) == (zeroVersion ? ["0"] : []))
        #expect(try await layoutSnapshot(url) == before)
        await storage.close()
    }

    @Test(.freshPostgreSQLDatabase, arguments: ["absent", "zero", "no-ledger"])
    func attachRefusesFrozenSchemaWithoutWriting(layout: String) async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await buildOldLayout(url)
        if layout == "zero" {
            _ = try await PostgreSQLTestDatabase.strings(
                "INSERT INTO moot._storagekit_meta VALUES ('schema_version:persistence-kit-layout', '0')", in: url)
        } else if layout == "no-ledger" {
            _ = try await PostgreSQLTestDatabase.strings("DROP TABLE moot._storagekit_meta", in: url)
        }
        let storage = makeLayoutStorage(url)
        let before = try await layoutSnapshot(url)
        let schema = SchemaDeclaration(kitID: "k", version: layout == "no-ledger" ? 1 : 2, tables: [])
        let error = await thrownStorageError { try await storage.openExistingForUpgrade(schema: schema) }
        #expect(error == .frozenSchemaRequiresMigration(kitID: "k", storedVersion: layout == "no-ledger" ? 0 : 1, declaredVersion: schema.version))
        #expect(try await layoutSnapshot(url) == before)
        await storage.close()
    }

    @Test(.freshPostgreSQLDatabase) func openStampsEmptyEstateBesideAnotherSchema() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        _ = try await PostgreSQLTestDatabase.strings("CREATE TABLE public.unrelated(id integer)", in: url)
        let storage = makeLayoutStorage(url)
        try await storage.open(schema: Self.kitK)
        await storage.close()
        #expect(try await layoutRow(url) == ["1"])
    }

    @Test(.freshPostgreSQLDatabase, arguments: ["open", "migrate", "upgrade"], ["none", "meta", "audit"])
    func refusesUnrelatedTablesWithoutWriting(operation: String, publicTable: String) async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        if publicTable == "meta" {
            _ = try await PostgreSQLTestDatabase.strings("CREATE TABLE public._storagekit_meta (key TEXT PRIMARY KEY, value TEXT NOT NULL)", in: url)
            _ = try await PostgreSQLTestDatabase.strings("INSERT INTO public._storagekit_meta VALUES ('schema_version:persistence-kit-layout','1')", in: url)
        } else if publicTable == "audit" {
            _ = try await PostgreSQLTestDatabase.strings("CREATE TABLE public._storagekit_audit (id integer)", in: url)
        }
        _ = try await PostgreSQLTestDatabase.strings("CREATE SCHEMA IF NOT EXISTS moot", in: url)
        _ = try await PostgreSQLTestDatabase.strings("CREATE TABLE moot.unrelated(id integer)", in: url)
        _ = try await PostgreSQLTestDatabase.strings("INSERT INTO moot.unrelated VALUES (7)", in: url)
        let storage = makeLayoutStorage(url)
        let before = try await layoutSnapshot(url)
        let error = await thrownStorageError {
            switch operation {
            case "open": try await storage.open(schema: Self.kitK)
            case "migrate": try await storage.migrate(to: Self.kitK)
            default: _ = try await upgradeStorageLayout(of: storage, admission: mintSchemaUpgradeAdmission())
            }
        }
        await storage.close()
        #expect(error == .notAPersistenceKitStore(location: "schema moot"))
        #expect(error?.description == "not a PersistenceKit store: schema moot holds tables but no PersistenceKit schema ledger and no _storagekit_audit table; nothing was written")
        #expect(try await layoutSnapshot(url) == before)
    }

    @Test(.freshPostgreSQLDatabase) func preLedgerAuditRequiresUpgrade() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await buildOldLayout(url)
        _ = try await PostgreSQLTestDatabase.strings("DROP TABLE moot._storagekit_meta", in: url)
        let storage = makeLayoutStorage(url)
        let before = try await layoutSnapshot(url)
        let error = await thrownStorageError { try await storage.open(schema: Self.kitK) }
        #expect(error == .storageLayoutRequiresMigration(storedVersion: 0, currentVersion: 1))
        #expect(try await layoutSnapshot(url) == before)
        _ = try await upgradeStorageLayout(of: storage, admission: mintSchemaUpgradeAdmission())
        await storage.close()
        #expect(try await layoutRow(url) == ["1"])
    }

    @Test(.freshPostgreSQLDatabase) func secondUpgradeCommitsNoChanges() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await buildOldLayout(url)
        let storage = makeLayoutStorage(url)
        let before = try await layoutSnapshot(url)
        _ = try await upgradeStorageLayout(of: storage, admission: mintSchemaUpgradeAdmission())
        #expect(try await layoutRow(url) == ["1"])
        let first = try await layoutSnapshot(url)
        #expect(first != before)
        _ = try await upgradeStorageLayout(of: storage, admission: mintSchemaUpgradeAdmission())
        #expect(try await layoutSnapshot(url) == first)
        await storage.close()
    }
}
