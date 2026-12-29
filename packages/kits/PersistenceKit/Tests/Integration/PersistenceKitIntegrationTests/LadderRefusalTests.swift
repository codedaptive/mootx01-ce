import Foundation
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite
import PersistenceKitSQLiteTestSupport
import PersistenceKitTestSupport
import Testing

@Suite(.persistenceScratchDirectory)
struct LadderRefusalTests: StorageLayoutLedgerFixtures {
    enum Refusal: CaseIterable { case storedAboveDeclared, tablesWithoutRow }

    @Test(arguments: Refusal.allCases)
    func sqliteAdmittedLadderRefusesBeforeAnyChange(_ refusal: Refusal) async throws {
        try await expectRefusal(refusal, on: makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("estate.sqlite")))
    }

    @Test(.freshPostgreSQLDatabase, arguments: Refusal.allCases)
    func postgreSQLAdmittedLadderRefusesBeforeAnyChange(_ refusal: Refusal) async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await expectRefusal(refusal, on: makeLayoutStorage(url))
    }

    private func expectRefusal(_ refusal: Refusal, on storage: any Storage) async throws {
        let owned = TableDeclaration(name: "owned_rows", columns: [.text("id")], primaryKey: ["id"])
        let fresh = TableDeclaration(name: "fresh_rows", columns: [.text("id")], primaryKey: ["id"])
        try await storage.open(schema: SchemaDeclaration(kitID: "Owner", version: 3, tables: [owned]))
        let (schema, expected): (SchemaDeclaration, StorageError) = switch refusal {
        case .storedAboveDeclared:
            (SchemaDeclaration(kitID: "Owner", version: 2, tables: [owned, fresh]),
             .schemaMismatch(expected: 2, actual: 3))
        case .tablesWithoutRow:
            (SchemaDeclaration(kitID: "Other", version: 1, tables: [owned, fresh], migrations: [
                Migration(fromVersion: 0, toVersion: 1, operations: [.dropTable(name: "owned_rows")])
            ]), .frozenSchemaRequiresMigration(kitID: "Other", storedVersion: 0, declaredVersion: 1))
        }
        await #expect(throws: expected) {
            try await migrateSchema(of: storage, to: schema, admission: mintSchemaUpgradeAdmission())
        }
        #expect(try await storage.schemaLedgerVersion(for: "Owner") == .version(3))
        #expect(try await storage.schemaLedgerVersion(for: "Other") == .version(0))
        #expect(try await storage.tableExists("owned_rows"))
        #expect(try await !storage.tableExists("fresh_rows"))
        await storage.close()
    }
}
