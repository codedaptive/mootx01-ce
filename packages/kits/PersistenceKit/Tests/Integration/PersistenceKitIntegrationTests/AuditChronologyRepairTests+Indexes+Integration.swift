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

extension AuditChronologyRepairTestsIntegration {
    @Test func wrongCoverageChronoIndexIsRebuilt() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        try AuditRepairFixtures.buildHealthyRowsEstate(at: url, chronoIndexDDL: AuditRepairFixtures.wrongCoverageChronoDDL)
        let storage = try SQLiteStorage(configuration: AuditRepairFixtures.configuration(url))
        let connection = await storage.backend.connection

        let columnsBefore = try AuditRepairFixtures.textRows(
            connection, "SELECT name FROM pragma_index_info('\(AuditRepairFixtures.chronoIndexName)') ORDER BY seqno")
        #expect(columnsBefore == ["physical_time", "logical_count"],
                "the fixture's index must cover the wrong columns; it covers \(columnsBefore)")

        let report = try await repairAuditChronology(of: storage, admission: mintSchemaUpgradeAdmission(), now: AuditRepairFixtures.fixedRepairNow)
        #expect(report.rowsRepaired == 0, "no row is damaged; got \(report.rowsRepaired)")
        #expect(report.rebuiltIndexes == [AuditRepairFixtures.chronoIndexName],
                "the wrongly covered index is rebuilt and reported; got \(report.rebuiltIndexes)")

        let columnsAfter = try AuditRepairFixtures.textRows(
            connection, "SELECT name FROM pragma_index_info('\(AuditRepairFixtures.chronoIndexName)') ORDER BY seqno")
        #expect(columnsAfter == ["physical_time", "logical_count", "node_id"],
                "the rebuilt index must cover the shipped columns; it covers \(columnsAfter)")
        let covering = try AuditRepairFixtures.usesCoveringIndex(connection, AuditRepairFixtures.chronoIndexName)
        #expect(covering, "the covering plan must read the rebuilt index")
        let mismatches = try AuditRepairFixtures.mismatchCount(connection, index: AuditRepairFixtures.chronoIndexName)
        #expect(mismatches == 0, "the rebuilt index must agree with the table; \(mismatches) entries differ")

        await storage.close()
    }

    @Test func rowOnlyDamageLeavesHealthyIndexesAlone() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        let damaged = try AuditRepairFixtures.buildRowOnlyDamageEstate(at: url)
        let storage = try SQLiteStorage(configuration: AuditRepairFixtures.configuration(url))
        let connection = await storage.backend.connection

        let integrityBefore = try AuditRepairFixtures.integrityResult(connection)
        #expect(integrityBefore == "ok",
                "the indexes must agree with the rows before repair, so only the rows are damaged; got \(integrityBefore)")

        let report = try await repairAuditChronology(of: storage, admission: mintSchemaUpgradeAdmission(), now: AuditRepairFixtures.fixedRepairNow)
        #expect(report.rowsRepaired == 1, "exactly the zero-sentinel row is damaged; got \(report.rowsRepaired)")
        #expect(report.rebuiltIndexes.isEmpty,
                "the indexes agree with the rows, so none is rebuilt; got \(report.rebuiltIndexes)")

        let decoded = try await storage.auditLog.eventsForRow(damaged)
        #expect(decoded.map(\.hlc) == [HLC(physicalTime: 1_000_000_000_000, logicalCount: 3, nodeID: 7)],
                "the damaged row must decode to its packed tuple; got \(decoded.map(\.hlc))")
        for index in AuditRepairFixtures.chronoIndexNames {
            let mismatches = try AuditRepairFixtures.mismatchCount(connection, index: index)
            #expect(mismatches == 0, "\(index) must still agree with the table; \(mismatches) entries differ")
        }

        await storage.close()
    }
}
