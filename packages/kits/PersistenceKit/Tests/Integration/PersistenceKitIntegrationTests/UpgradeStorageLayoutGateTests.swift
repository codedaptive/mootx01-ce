import Foundation
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import PersistenceKitSchemaMigrations
import Testing

struct UpgradeStorageLayoutGateTests: StorageLayoutLedgerFixtures {
    @Test(.freshPostgreSQLDatabase)
    func layoutHopOnEmptyDatabaseThenOpenSucceeds() async throws {
        let storage = makeLayoutStorage(try #require(PostgreSQLTestDatabase.url))
        _ = try await upgradeStorageLayout(of: storage, admission: mintSchemaUpgradeAdmission())
        try await storage.open(schema: SchemaDeclaration(kitID: "journal", version: 1, tables: [
            TableDeclaration(name: "entries", columns: [.text("id")], primaryKey: ["id"], appendOnly: true)
        ]))
        _ = try await storage.rowStore.insert(table: "entries", values: ["id": .text("first")])
        let rows = try await storage.rowStore.query(table: "entries")
        #expect(rows.map { $0["id"] } == [.text("first")])
        await storage.close()
    }

    @Test(.freshPostgreSQLDatabase, arguments: [false, true])
    func upgradeStorageLayoutPostgreSQL(current: Bool) async throws {
        let url = try #require(PostgreSQLTestDatabase.url)
        if !current {
            try await buildOldLayout(url)
        }
        let storage = makeLayoutStorage(url)
        if current {
            try await storage.open(schema: Self.kitK)
        }
        _ = try await PostgreSQLTestDatabase.strings("""
            INSERT INTO moot._storagekit_audit
            (event_id, hlc, physical_time, logical_count, node_id, estate_uuid, row_id, verb,
             after_adjective, after_operational, after_provenance, after_lattice_anchor, actor)
            VALUES ('event', 1, 1, 0, 0, 'estate', 'row', 'insert', 0, 0, 0, 0, 'tester')
            """, in: url)
        let before = try await layoutSnapshot(url)
        if current {
            let report = try await upgradeStorageLayout(of: storage, admission: mintSchemaUpgradeAdmission())
            #expect(report.fromVersion == 1)
            #expect(report.toVersion == 1)
            #expect(report.archivedRelations.isEmpty)
        } else {
            do {
                _ = try await upgradeStorageLayout(of: storage, admission: nil)
                Issue.record("Expected schema upgrade admission to be refused")
            } catch {
                #expect(error is SchemaUpgradeNotAdmitted)
                #expect(String(describing: error).contains("run mootx01 upgrade"))
            }
        }
        #expect(try await layoutSnapshot(url) == before)
        await storage.close()
    }
}
