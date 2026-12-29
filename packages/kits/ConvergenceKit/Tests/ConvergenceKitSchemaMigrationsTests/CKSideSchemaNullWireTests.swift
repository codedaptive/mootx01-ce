import Testing
import ConvergenceKit
import ConvergenceKitSchemaMigrations
import PersistenceKit
import PersistenceKitSchemaMigrations

@Suite("CKSideSchema v9 wire migration")
struct CKSideSchemaNullWireTests {

    @Test func admittedUpgradeLeavesV9RowsWithNullWires() async throws {
        try await CKSideSchemaNullWireSetup.expectSideSchemaTablesUnchanged { storage in
            let upgrades = try await upgradeConvergenceKitSchema(
                storage: storage, admission: mintSchemaUpgradeAdmission())
            #expect(upgrades == [
                ConvergenceKitSchemaUpgrade(kitID: "ConvergenceKit", storedVersion: 9, reachedVersion: 11),
                ConvergenceKitSchemaUpgrade(kitID: "ConvergenceKitFederation", storedVersion: 0, reachedVersion: 0),
            ])
            #expect(try await storage.currentSchemaVersion(for: "ConvergenceKit") == 11)
            let wires = try await CKSideSchemaMetaRows.read(
                storage, table: "_ck_sync_meta", columns: ["sync_hlc_wire"])
            #expect(wires == Array(repeating: ["sync_hlc_wire": .null], count: 5))
        }
    }

    @Test func ensureRefusesV9WithoutDeclaringWire() async throws {
        try await CKSideSchemaNullWireSetup.expectSideSchemaTablesUnchanged { storage in
            await #expect(throws: StorageError.frozenSchemaRequiresMigration(
                kitID: "ConvergenceKit", storedVersion: 9, declaredVersion: 11)) {
                try await CKSideSchema.ensure(storage: storage)
            }
            let version = try await storage.currentSchemaVersion(for: "ConvergenceKit")
            #expect(version == 9)
            await #expect(throws: StorageError.undeclaredColumn(table: "_ck_sync_meta", column: "sync_hlc_wire")) {
                _ = try await CKSideSchemaMetaRows.read(storage, table: "_ck_sync_meta", columns: ["sync_hlc_wire"])
            }
        }
    }
}
