@testable import PersistenceKitSchemaMigrationsTestSupport
import PersistenceKitSchemaMigrations
import PersistenceKitSQLiteTestSupport
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SubstrateTypes
import Testing

import PersistenceKitPostgreSQLTestSupport

@Suite(.persistenceScratchDirectory)
struct LadderTransactionTests {
    @Test(arguments: ["atomicFailure", "plainFailure"])
    func ladderTransaction(_ scenario: String) async throws {
        let storage = try makePlaintextSQLiteStorage(PersistenceScratchDirectory.url("transaction.sqlite"))
        let base = MigrationLayouts.baseLayout()
        let failed = MigrationLayouts.laterHopFailingLayout()
            try await storage.open(schema: base)
            let id = UUID()
            _ = try await storage.rowStore.insert(table: "records", values: ["id": .uuid(id), "name": .text("seed")])
            let error = await thrownStorageError {
                if scenario == "atomicFailure" { try await storage.transaction { _ in
                    try await migrateSchema(of: storage, to: failed, admission: mintSchemaUpgradeAdmission())
                } }
                else { try await migrateSchema(of: storage, to: failed, admission: mintSchemaUpgradeAdmission()) }
            }
            if case .migrationFailed(let version, _) = error {
                #expect(version == 3)
            } else {
                Issue.record("expected migrationFailed for version 3, got \(String(describing: error))")
            }
            if scenario == "atomicFailure" {
                #expect(try await storage.currentSchemaVersion(for: "MigrateOwner") == 1)
                #expect(try await storage.tableExists("linked") == false)
                await #expect(throws: (any Error).self) {
                    _ = try await storage.rowStore.update(table: "records", values: ["ref_id": .uuid(UUID())], where: .eq(Column(table: "records", name: "id"), .uuid(id)))
                }
                let probe = SchemaDeclaration(kitID: "Probe", version: 1, tables: [MigrationLayouts.changedRecords])
                let registryError = await thrownStorageError { try await storage.migrate(to: probe) }
                if case .constraintViolation = registryError {} else { Issue.record("expected base declaration to remain registered") }
            } else {
                #expect(try await storage.currentSchemaVersion(for: "MigrateOwner") == 2)
                #expect(try await storage.tableExists("linked"))
            }
        await storage.close()
    }
}
