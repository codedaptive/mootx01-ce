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
struct AuditChronologyRepairTestsIntegration {
    @Test func repeatedRepairOnARepairedEstateWritesNothing() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        _ = try AuditRepairFixtures.buildHistoricalEstate(at: url)
        let storage = try SQLiteStorage(configuration: AuditRepairFixtures.configuration(url))
        let observer = try SQLiteConnection(url: url, busyTimeout: 5)

        _ = try await repairAuditChronology(of: storage, admission: mintSchemaUpgradeAdmission(), now: AuditRepairFixtures.fixedRepairNow)
        let before = try await AuditRepairFixtures.writeProbe(storage, observer: observer)
        let repeated = try await repairAuditChronology(of: storage, admission: mintSchemaUpgradeAdmission(), now: AuditRepairFixtures.fixedRepairNow)
        let after = try await AuditRepairFixtures.writeProbe(storage, observer: observer)

        #expect(repeated.rowsRepaired == 0 && repeated.rebuiltIndexes.isEmpty,
                "a repaired estate reports nothing; got \(repeated.rowsRepaired) and \(repeated.rebuiltIndexes)")
        #expect(after == before, "a repeated repair must write nothing; \(before) became \(after)")

        observer.close()
        await storage.close()
    }

    @Test func healthyEstateRepairWritesNothing() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        let storage = try SQLiteStorage(configuration: AuditRepairFixtures.configuration(url))
        try await storage.open(schema: SchemaDeclaration(kitID: "AuditChronologyRepair", version: 1, tables: []))
        let row = UUID()
        let stamps = [
            HLC(physicalTime: 1_700_000_000_000_000, logicalCount: Int32.max, nodeID: Int32.max),
            HLC(physicalTime: 0, logicalCount: 2, nodeID: 1),
            HLC(physicalTime: 0, logicalCount: Int32.max, nodeID: Int32.max),
            HLC(physicalTime: 0, logicalCount: 0, nodeID: 0),
        ]
        for stamp in stamps {
            try await storage.auditLog.append(AuditRepairFixtures.auditEvent(row: row, hlc: stamp))
        }
        let connection = await storage.backend.connection
        let observer = try SQLiteConnection(url: url, busyTimeout: 5)
        let before = try await AuditRepairFixtures.writeProbe(storage, observer: observer)

        let report = try await repairAuditChronology(of: storage, admission: mintSchemaUpgradeAdmission(), now: AuditRepairFixtures.fixedRepairNow)
        let after = try await AuditRepairFixtures.writeProbe(storage, observer: observer)

        #expect(report.rowsRepaired == 0 && report.rebuiltIndexes.isEmpty,
                "a healthy estate reports nothing; got \(report.rowsRepaired) and \(report.rebuiltIndexes)")
        #expect(after == before, "a healthy repair must write nothing; \(before) became \(after)")
        let preserved = try await storage.auditLog.eventsForRow(row)
        #expect(preserved.map(\.hlc) == stamps.sorted(),
                "all intact tuples, including physical-zero full-width components, must survive exactly; got \(preserved.map(\.hlc))")
        let integrity = try AuditRepairFixtures.integrityResult(connection)
        #expect(integrity == "ok", "a healthy estate must pass integrity_check; got \(integrity)")

        observer.close()
        await storage.close()
    }

    @Test(arguments: AuditRepairFixtures.nullCases)
    func nullChronoComponentRecoversTheWholeTuple(_ nullCase: AuditRepairFixtures.NullCase) async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        let rows = try AuditRepairFixtures.buildNullEstate(at: url, nullCase: nullCase)
        let storage = try SQLiteStorage(configuration: AuditRepairFixtures.configuration(url))
        let connection = await storage.backend.connection

        let report = try await repairAuditChronology(of: storage, admission: mintSchemaUpgradeAdmission(), now: AuditRepairFixtures.fixedRepairNow)
        #expect(report.rowsRepaired == 1,
                "only the NULL-component row is damaged; got \(report.rowsRepaired)")
        #expect(report.rebuiltIndexes.isEmpty,
                "the indexes agree with the rows, so none is rebuilt; got \(report.rebuiltIndexes)")

        let decoded = try await storage.auditLog.eventsForRow(rows.target)
        #expect(decoded.map(\.hlc) == [nullCase.expected],
                "the row must decode to \(nullCase.expected); got \(decoded.map(\.hlc))")

        let nullComponents = try AuditRepairFixtures.scalarValue(
            connection,
            "SELECT COUNT(*) FROM \"_storagekit_audit\" WHERE \"physical_time\" IS NULL OR \"logical_count\" IS NULL OR \"node_id\" IS NULL")
        #expect(nullComponents == 0, "no chronological component may stay NULL; \(nullComponents) rows do")

        let zeroPacked = try await storage.auditLog.eventsForRow(rows.zeroPacked)
        #expect(zeroPacked.map(\.hlc) == [HLC(physicalTime: 0, logicalCount: 0, nodeID: 0)],
                "a complete packed-zero row must be preserved; got \(zeroPacked.map(\.hlc))")
        let physicalZero = try await storage.auditLog.eventsForRow(rows.physicalZero)
        #expect(physicalZero.map(\.hlc) == [HLC(physicalTime: 0, logicalCount: 2, nodeID: 1)],
                "a physical-zero row with nonzero logical and node must be preserved; got \(physicalZero.map(\.hlc))")
        let fullWidth = try await storage.auditLog.eventsForRow(rows.fullWidth)
        #expect(fullWidth.map(\.hlc) == [HLC(physicalTime: 1_700_000_000_000_000, logicalCount: 7, nodeID: 3)],
                "a full-width modern tuple must be preserved; got \(fullWidth.map(\.hlc))")

        let integrity = try AuditRepairFixtures.integrityResult(connection)
        #expect(integrity == "ok", "integrity_check must pass after repair; got \(integrity)")

        await storage.close()
    }
}
