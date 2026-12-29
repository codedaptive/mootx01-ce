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

@Suite("Audit chronology repair: S-72 upgrade check", .persistenceScratchDirectory)
struct AuditChronologyRepairTests {


    @Test func historicalShapeIsDetectedAndRepairedExactly() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        let rows = try AuditRepairFixtures.buildHistoricalEstate(at: url)
        let storage = try SQLiteStorage(configuration: AuditRepairFixtures.configuration(url))
        let connection = await storage.backend.connection

        let integrityBefore = try AuditRepairFixtures.integrityResult(connection)
        #expect(integrityBefore != "ok", "the historical shape must fail integrity_check; got \(integrityBefore)")
        for index in AuditRepairFixtures.chronoIndexNames {
            let mismatches = try AuditRepairFixtures.mismatchCount(connection, index: index)
            #expect(mismatches > 0, "\(index) must hold entries that disagree with the table before repair")
            let covering = try AuditRepairFixtures.usesCoveringIndex(connection, index)
            #expect(covering, "the covering plan must read \(index) before repair")
        }

        let report = try await repairAuditChronology(of: storage, admission: mintSchemaUpgradeAdmission(), now: AuditRepairFixtures.fixedRepairNow)
        #expect(report.rowsRepaired == 2,
                "the two zero sentinels with nonzero packed values are missed; got \(report.rowsRepaired)")
        #expect(report.rebuiltIndexes == AuditRepairFixtures.chronoIndexNames,
                "both indexes hold stale entries, reported in lexical order; got \(report.rebuiltIndexes)")

        let integrityAfter = try AuditRepairFixtures.integrityResult(connection)
        #expect(integrityAfter == "ok", "integrity_check must pass after repair; got \(integrityAfter)")
        for index in AuditRepairFixtures.chronoIndexNames {
            let mismatches = try AuditRepairFixtures.mismatchCount(connection, index: index)
            #expect(mismatches == 0, "\(index) must agree with the table after repair; \(mismatches) entries differ")
            let covering = try AuditRepairFixtures.usesCoveringIndex(connection, index)
            #expect(covering, "the covering plan must read \(index) after repair")
        }

        let zeroPacked = try AuditRepairFixtures.splitValues(connection, rows.zeroPacked)
        #expect(zeroPacked == [0, 0, 0], "a packed-zero row stays at (0, 0, 0); got \(zeroPacked)")
        let physicalZero = try AuditRepairFixtures.splitValues(connection, rows.physicalZero)
        #expect(physicalZero == [0, 2, 1],
                "a physical-zero row with nonzero logical and node is intact; got \(physicalZero)")
        let missedSecond = try AuditRepairFixtures.splitValues(connection, rows.missedSecond)
        #expect(missedSecond == [42, 1, 2], "the second missed sentinel must decode; got \(missedSecond)")
        let missedFirst = try AuditRepairFixtures.splitValues(connection, rows.missedFirst)
        #expect(missedFirst == [1_000_000_000_000, 3, 7], "the first missed sentinel must decode; got \(missedFirst)")
        let fullWidth = try AuditRepairFixtures.splitValues(connection, rows.fullWidth)
        #expect(fullWidth == [1_700_000_000_000_000, 7, 3],
                "a full-width modern tuple must be left as it was; got \(fullWidth)")

        let handle = try #require(connection.handle, "the repair connection has no handle")
        let dqs = try AuditRepairFixtures.dqsState(handle)
        #expect(dqs.dml == 0 && dqs.ddl == 0,
                "the repair connection must stay DQS-off; it reports dml=\(dqs.dml) ddl=\(dqs.ddl)")

        await storage.close()
    }

    @Test func repairedEstateReadsInChronologicalOrderThroughTheShippedLog() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        let rows = try AuditRepairFixtures.buildHistoricalEstate(at: url)
        let storage = try SQLiteStorage(configuration: AuditRepairFixtures.configuration(url))
        _ = try await repairAuditChronology(of: storage, admission: mintSchemaUpgradeAdmission(), now: AuditRepairFixtures.fixedRepairNow)

        let everything = try await storage.auditLog.iterate(after: nil, rowID: nil, limit: 100)
        #expect(everything.map(\.hlc) == AuditRepairFixtures.historicalChronology,
                "the global read must follow chronological order; got \(everything.map(\.hlc))")

        var paged: [HLC] = []
        var cursor: HLC? = nil
        for _ in 0..<10 {
            let page = try await storage.auditLog.iterate(after: cursor, rowID: nil, limit: 2)
            if page.isEmpty { break }
            paged += page.map(\.hlc)
            cursor = page.last?.hlc
        }
        #expect(paged == AuditRepairFixtures.historicalChronology,
                "cursor paging must visit each event once, in order; got \(paged)")

        let missedFirst = try await storage.auditLog.eventsForRow(rows.missedFirst)
        #expect(missedFirst.map(\.hlc) == [HLC(physicalTime: 1_000_000_000_000, logicalCount: 3, nodeID: 7)],
                "the row history must decode the restored tuple; got \(missedFirst.map(\.hlc))")
        let missedSecond = try await storage.auditLog.eventsForRow(rows.missedSecond)
        #expect(missedSecond.map(\.hlc) == [HLC(physicalTime: 42, logicalCount: 1, nodeID: 2)],
                "the row history must decode the restored tuple; got \(missedSecond.map(\.hlc))")

        await storage.close()
    }
}
