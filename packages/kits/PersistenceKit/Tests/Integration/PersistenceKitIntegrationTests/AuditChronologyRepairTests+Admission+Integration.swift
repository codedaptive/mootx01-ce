@testable import PersistenceKitSchemaMigrationsTestSupport
import Foundation
import PersistenceKit
import PersistenceKitSchemaMigrations
@testable import PersistenceKitSQLite
import PersistenceKitSQLiteTestSupport
import PersistenceKitTestSupport
import Testing

extension AuditChronologyRepairTestsIntegration {
    @Test func epochNowIsRefusedOnACurrentEstate() async throws {
        let url = PersistenceScratchDirectory.url("current.sqlite")
        let storage = try makePlaintextSQLiteStorage(url)
        try await storage.open(schema: SchemaDeclaration(kitID: "AuditChronologyRepair", version: 1, tables: []))
        #expect(try await storage.backend.storageLayoutVersion() == 1)
        let failure = await AuditRepairFixtures.repairFailure(storage, now: Date(timeIntervalSince1970: 0))
        #expect((failure as? StorageError) == .invalidConfiguration(
            reason: "audit chronology repair now must not format to the epoch sentinel"))
        await storage.close()
    }

    @Test func repairRunsOncePerEstate() async throws {
        let url = PersistenceScratchDirectory.url("once.sqlite")
        let row = try AuditRepairFixtures.buildRowOnlyDamageEstate(at: url)
        let storage = try makePlaintextSQLiteStorage(url)
        let admission = mintSchemaUpgradeAdmission()
        let first = try await repairAuditChronology(of: storage, admission: admission, now: AuditRepairFixtures.fixedRepairNow)
        #expect(first.rowsRepaired == 1)
        let connection = await storage.backend.connection
        #expect(try AuditRepairFixtures.splitValues(connection, row) == [1_000_000_000_000, 3, 7])
        let upgraded = try await upgradeStorageLayout(of: storage, admission: admission)
        #expect(upgraded.fromVersion == 0 && upgraded.toVersion == 1)
        try connection.exec("UPDATE _storagekit_audit SET physical_time = 0, logical_count = 0, node_id = 0 WHERE row_id = '\(row.uuidString)'")
        let second = try await repairAuditChronology(of: storage, admission: admission, now: AuditRepairFixtures.fixedRepairNow)
        #expect(second.rowsRepaired == 0 && second.rebuiltIndexes.isEmpty)
        #expect(try AuditRepairFixtures.splitValues(connection, row) == [0, 0, 0])
        await storage.close()
    }
}
