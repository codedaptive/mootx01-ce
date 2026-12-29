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
    @Test func firstNonIntegerPackedRowInRowidOrderIsReported() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        let rows = try AuditRepairFixtures.buildNonIntegerPackedEstate(at: url, packedLiteral: "0.5")
        let storage = try SQLiteStorage(configuration: AuditRepairFixtures.configuration(url))
        let connection = await storage.backend.connection
        let secondDamaged = UUID()
        try connection.exec(AuditRepairFixtures.auditInsertSQL(row: secondDamaged, packedLiteral: "'abc'", split: [5, 5, 5]))
        let observer = try SQLiteConnection(url: url, busyTimeout: 5)

        let offendersBefore = try AuditRepairFixtures.textRows(connection, """
            SELECT quote("hlc") FROM "_storagekit_audit" NOT INDEXED
            WHERE typeof("hlc") != 'integer' ORDER BY rowid
            """)
        #expect(offendersBefore == ["0.5", "'abc'"], "REAL must precede TEXT in rowid order")
        let mismatchesBefore = try AuditRepairFixtures.chronoIndexNames.map { try AuditRepairFixtures.mismatchCount(connection, index: $0) }
        #expect(mismatchesBefore.allSatisfy { $0 > 0 }, "both stale indexes must expose repair work")
        let before = try await AuditRepairFixtures.writeProbe(storage, observer: observer)

        let failure = await AuditRepairFixtures.repairFailure(storage, now: AuditRepairFixtures.fixedRepairNow)
        #expect((failure as? StorageError) == .corruptStoredValue(
            table: "_storagekit_audit", column: "hlc", storedText: "0.5"),
                "the first offending row in rowid order must be reported; got \(String(describing: failure))")

        let after = try await AuditRepairFixtures.writeProbe(storage, observer: observer)
        #expect(after == before, "a refused repair must not write; \(before) became \(after)")
        let mismatchesAfter = try AuditRepairFixtures.chronoIndexNames.map { try AuditRepairFixtures.mismatchCount(connection, index: $0) }
        #expect(mismatchesAfter == mismatchesBefore, "both stale indexes must remain unchanged")
        let firstPacked = try AuditRepairFixtures.storedHLCQuote(connection, rows.damaged)
        let secondPacked = try AuditRepairFixtures.storedHLCQuote(connection, secondDamaged)
        #expect(firstPacked == "0.5" && secondPacked == "'abc'", "both offenders keep their packed values")
        for damaged in [rows.damaged, secondDamaged] {
            let intact = try AuditRepairFixtures.tableRowCount(
                connection, damaged, matching: "\"physical_time\" = 5 AND \"logical_count\" = 5 AND \"node_id\" = 5")
            #expect(intact == 1, "each offender keeps its complete split tuple")
        }
        let sentinel = try AuditRepairFixtures.tableRowCount(
            connection, rows.sentinel,
            matching: "\"physical_time\" = 0 AND \"logical_count\" = 0 AND \"node_id\" = 0 AND \"hlc\" = \(AuditRepairFixtures.packedFirst)")
        #expect(sentinel == 1, "the eligible sentinel must remain unchanged")

        observer.close()
        await storage.close()
    }
}
