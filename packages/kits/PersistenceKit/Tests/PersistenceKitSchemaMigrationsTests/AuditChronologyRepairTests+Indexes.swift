@testable import PersistenceKitSchemaMigrationsTestSupport
import PersistenceKitSchemaMigrations
import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitTestSupport
import PersistenceKitSQLiteConfig
@testable import PersistenceKitSQLite
import SQLCipher

extension AuditChronologyRepairTests {
    @Test(arguments: AuditRepairFixtures.StaleIndex.allCases)
    func staleIndexAloneIsRebuiltWithoutWritingARow(_ stale: AuditRepairFixtures.StaleIndex) async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        try AuditRepairFixtures.buildSingleStaleIndexEstate(at: url, stale: stale)
        let storage = try SQLiteStorage(configuration: AuditRepairFixtures.configuration(url))
        let connection = await storage.backend.connection
        let observer = try SQLiteConnection(url: url, busyTimeout: 5)

        let staleBefore = try AuditRepairFixtures.mismatchCount(connection, index: stale.name)
        #expect(staleBefore > 0, "\(stale.name) must hold entries that disagree with the table")
        let healthyBefore = try AuditRepairFixtures.mismatchCount(connection, index: stale.other.name)
        #expect(healthyBefore == 0, "\(stale.other.name) must agree with the table; \(healthyBefore) entries differ")
        let before = try await AuditRepairFixtures.writeProbe(storage, observer: observer)

        let report = try await repairAuditChronology(of: storage, admission: mintSchemaUpgradeAdmission(), now: AuditRepairFixtures.fixedRepairNow)
        let after = try await AuditRepairFixtures.writeProbe(storage, observer: observer)

        #expect(report.rowsRepaired == 0, "no row is damaged; got \(report.rowsRepaired)")
        #expect(report.rebuiltIndexes == [stale.name],
                "only the stale index is rebuilt and reported; got \(report.rebuiltIndexes)")
        #expect(after.totalChanges == before.totalChanges,
                "an index rebuild writes no row; total_changes moved from \(before.totalChanges) to \(after.totalChanges)")
        let staleAfter = try AuditRepairFixtures.mismatchCount(connection, index: stale.name)
        #expect(staleAfter == 0, "\(stale.name) must agree with the table after repair; \(staleAfter) entries differ")
        let integrity = try AuditRepairFixtures.integrityResult(connection)
        #expect(integrity == "ok", "integrity_check must pass after repair; got \(integrity)")

        observer.close()
        await storage.close()
    }

    @Test func missingChronoIndexIsRebuilt() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        try AuditRepairFixtures.buildHealthyRowsEstate(at: url, chronoIndexDDL: nil)
        let storage = try SQLiteStorage(configuration: AuditRepairFixtures.configuration(url))
        let connection = await storage.backend.connection

        let existsBefore = try AuditRepairFixtures.scalarValue(connection, AuditRepairFixtures.indexCountSQL(AuditRepairFixtures.chronoIndexName))
        #expect(existsBefore == 0, "the fixture must lack \(AuditRepairFixtures.chronoIndexName)")

        let report = try await repairAuditChronology(of: storage, admission: mintSchemaUpgradeAdmission(), now: AuditRepairFixtures.fixedRepairNow)
        #expect(report.rowsRepaired == 0, "no row is damaged; got \(report.rowsRepaired)")
        #expect(report.rebuiltIndexes == [AuditRepairFixtures.chronoIndexName],
                "the missing index is rebuilt and reported; got \(report.rebuiltIndexes)")

        let existsAfter = try AuditRepairFixtures.scalarValue(connection, AuditRepairFixtures.indexCountSQL(AuditRepairFixtures.chronoIndexName))
        #expect(existsAfter == 1, "the rebuilt index must exist; \(existsAfter) found")
        let covering = try AuditRepairFixtures.usesCoveringIndex(connection, AuditRepairFixtures.chronoIndexName)
        #expect(covering, "the covering plan must read the rebuilt index")
        let integrity = try AuditRepairFixtures.integrityResult(connection)
        #expect(integrity == "ok", "integrity_check must pass after repair; got \(integrity)")

        await storage.close()
    }
}
