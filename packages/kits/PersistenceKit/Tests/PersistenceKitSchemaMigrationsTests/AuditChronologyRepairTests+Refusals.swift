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
    @Test(arguments: AuditRepairFixtures.RefusalShape.allCases)
    func nullPackedSourceRefusesBeforeAnyWrite(_ shape: AuditRepairFixtures.RefusalShape) async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        try AuditRepairFixtures.buildRefusalEstate(at: url, shape: shape)
        let storage = try SQLiteStorage(configuration: AuditRepairFixtures.configuration(url))
        let connection = await storage.backend.connection
        let observer = try SQLiteConnection(url: url, busyTimeout: 5)

        let mismatchBefore = try AuditRepairFixtures.mismatchCount(connection, index: AuditRepairFixtures.chronoIndexName)
        #expect(mismatchBefore > 0,
                "the stale chronological index must be present, or the no-DDL check proves nothing")
        let before = try await AuditRepairFixtures.writeProbe(storage, observer: observer)

        let failure = await AuditRepairFixtures.repairFailure(storage, now: AuditRepairFixtures.fixedRepairNow)
        #expect((failure as? StorageError) == .corruptStoredValue(
            table: "_storagekit_audit", column: "hlc", storedText: "NULL"),
                "a NULL packed hlc must identify the corrupt source and literal NULL; got \(String(describing: failure))")

        let after = try await AuditRepairFixtures.writeProbe(storage, observer: observer)
        #expect(after == before, "a refused repair must not write; \(before) became \(after)")
        let mismatchAfter = try AuditRepairFixtures.mismatchCount(connection, index: AuditRepairFixtures.chronoIndexName)
        #expect(mismatchAfter == mismatchBefore,
                "a refused repair must not touch the index; mismatches went from \(mismatchBefore) to \(mismatchAfter)")
        let nullRows = try AuditRepairFixtures.scalarValue(connection, "SELECT COUNT(*) FROM \"_storagekit_audit\" WHERE \"hlc\" IS NULL")
        #expect(nullRows == 1, "the NULL-packed row must be left as it was; \(nullRows) NULL rows remain")

        observer.close()
        await storage.close()
    }

    @Test(arguments: AuditRepairFixtures.nonIntegerPackedCases)
    func nonIntegerPackedSourceRefusesBeforeAnyWrite(_ packedCase: AuditRepairFixtures.NonIntegerPackedCase) async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        let rows = try AuditRepairFixtures.buildNonIntegerPackedEstate(at: url, packedLiteral: packedCase.packedLiteral)
        let storage = try SQLiteStorage(configuration: AuditRepairFixtures.configuration(url))
        let connection = await storage.backend.connection
        let observer = try SQLiteConnection(url: url, busyTimeout: 5)

        let mismatchBefore = try AuditRepairFixtures.mismatchCount(connection, index: AuditRepairFixtures.chronoIndexName)
        #expect(mismatchBefore > 0,
                "the stale chronological index must be present, or the no-DDL check proves nothing")
        let storedBefore = try AuditRepairFixtures.storedHLCQuote(connection, rows.damaged)
        #expect(storedBefore == packedCase.storedText,
                "the fixture must store \(packedCase.storedText); it stores \(storedBefore)")
        let before = try await AuditRepairFixtures.writeProbe(storage, observer: observer)

        let failure = await AuditRepairFixtures.repairFailure(storage, now: AuditRepairFixtures.fixedRepairNow)
        #expect((failure as? StorageError) == .corruptStoredValue(
            table: "_storagekit_audit", column: "hlc", storedText: packedCase.storedText),
                "a non-INTEGER packed hlc must identify the corrupt source and its stored value; got \(String(describing: failure))")

        let after = try await AuditRepairFixtures.writeProbe(storage, observer: observer)
        #expect(after == before, "a refused repair must not write; \(before) became \(after)")
        let mismatchAfter = try AuditRepairFixtures.mismatchCount(connection, index: AuditRepairFixtures.chronoIndexName)
        #expect(mismatchAfter == mismatchBefore,
                "a refused repair must not touch the index; mismatches went from \(mismatchBefore) to \(mismatchAfter)")
        let storedAfter = try AuditRepairFixtures.storedHLCQuote(connection, rows.damaged)
        #expect(storedAfter == packedCase.storedText,
                "the non-INTEGER packed hlc must be left as it was; it went from \(storedBefore) to \(storedAfter)")
        let damagedSplit = try AuditRepairFixtures.tableRowCount(
            connection, rows.damaged,
            matching: "\"physical_time\" = 5 AND \"logical_count\" = 5 AND \"node_id\" = 5")
        #expect(damagedSplit == 1, "the bad row's complete split tuple must be left as it was; \(damagedSplit) rows match")
        let sentinel = try AuditRepairFixtures.tableRowCount(
            connection, rows.sentinel,
            matching: "\"physical_time\" = 0 AND \"logical_count\" = 0 AND \"node_id\" = 0 AND \"hlc\" = \(AuditRepairFixtures.packedFirst)")
        #expect(sentinel == 1,
                "the eligible sentinel row must stay a zero sentinel with its packed value; \(sentinel) rows match")

        observer.close()
        await storage.close()
    }
}
