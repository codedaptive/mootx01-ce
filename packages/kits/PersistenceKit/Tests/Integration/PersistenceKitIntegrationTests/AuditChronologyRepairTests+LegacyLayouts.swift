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


    @Test(arguments: AuditRepairFixtures.SplitLayout.all)
    func push1_missing_split_subsets_recover_entire_tuple(_ layout: AuditRepairFixtures.SplitLayout) async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        let rows = AuditRepairFixtures.pushRows(layout)
        try AuditRepairFixtures.buildPushEstate(at: url, split: layout.present, hasReason: false, rows: rows,
                                 packedIndexes: AuditRepairFixtures.packedIndexNames, chronoIndexes: layout.missing.isEmpty)
        let storage = try SQLiteStorage(configuration: AuditRepairFixtures.configuration(url))
        let connection = await storage.backend.connection

        let outcome = await AuditRepairFixtures.repairOutcome(storage, now: AuditRepairFixtures.fixedRepairNow)
        let report = try? outcome.get()
        #expect(report != nil, "\(layout.testDescription) must repair, not refuse; got \(outcome)")
        guard let report else {
            await storage.close()
            return
        }

        let expectedRepaired: Int64 = layout.missing.isEmpty ? 0 : Int64(rows.count)
        #expect(report.rowsRepaired == expectedRepaired,
                "\(layout.testDescription): expected \(expectedRepaired) rows restored, got \(report.rowsRepaired)")
        let expectedRebuilt: [String] = layout.missing.isEmpty ? [] : AuditRepairFixtures.chronoIndexNames
        #expect(report.rebuiltIndexes == expectedRebuilt,
                "\(layout.testDescription): the report names only chronological indexes; got \(report.rebuiltIndexes)")

        let columns = try AuditRepairFixtures.auditColumns(connection)
        #expect(columns.contains("reason"), "the repair must add the reason column; columns are \(columns)")
        for column in AuditRepairFixtures.splitColumnNames {
            #expect(columns.contains(column), "the repair must leave \(column) on the table; columns are \(columns)")
        }
        let indexes = try AuditRepairFixtures.auditIndexNames(connection)
        for name in AuditRepairFixtures.packedIndexNames {
            #expect(indexes.contains(name) == false, "the repair must drop packed index \(name); indexes are \(indexes)")
        }
        for row in rows {
            let split = try AuditRepairFixtures.splitValues(connection, row.id)
            #expect(split == row.expected,
                    "\(layout.testDescription): packed \(row.packedLiteral) must decode to \(row.expected); got \(split)")
        }
        let integrity = try AuditRepairFixtures.integrityResult(connection)
        #expect(integrity == "ok", "integrity_check must pass after repair; got \(integrity)")

        await storage.close()
    }

    @Test(arguments: ["event_id", "hlc", "row_id"])
    func push1_invariant_columns_refuse_before_mutation(_ missing: String) async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        try AuditRepairFixtures.buildPushEstate(at: url, split: [], hasReason: false, omit: missing, rows: [],
                                 packedIndexes: AuditRepairFixtures.packedIndexNames, chronoIndexes: false,
                                 ledger: AuditRepairFixtures.integerZeroLedger)
        let storage = try SQLiteStorage(configuration: AuditRepairFixtures.configuration(url))
        let connection = await storage.backend.connection
        let observer = try SQLiteConnection(url: url, busyTimeout: 5)

        let columnsBefore = try AuditRepairFixtures.auditColumns(connection)
        let indexesBefore = try AuditRepairFixtures.auditIndexNames(connection)
        let ledgerBefore = try AuditRepairFixtures.ledgerLines(connection)
        let before = try await AuditRepairFixtures.writeProbe(storage, observer: observer)

        let failure = await AuditRepairFixtures.repairFailure(storage, now: AuditRepairFixtures.fixedRepairNow)
        if case let .invalidQuery(detail)? = failure as? StorageError {
            #expect(detail.contains(missing), "the refusal must name the missing column \(missing); got \(detail)")
            for legacy in ["physical_time", "logical_count", "node_id", "reason"] {
                #expect(detail.contains(legacy) == false,
                        "the refusal must name only invariant columns; it names \(legacy): \(detail)")
            }
        } else {
            Issue.record("a missing invariant column must refuse with invalidQuery; got \(String(describing: failure))")
        }

        #expect(try AuditRepairFixtures.auditColumns(connection) == columnsBefore, "the refusal must not add columns")
        #expect(try AuditRepairFixtures.auditIndexNames(connection) == indexesBefore, "the refusal must not drop or create indexes")
        #expect(try AuditRepairFixtures.ledgerLines(connection) == ledgerBefore, "the refusal must not normalize the ledger")
        let after = try await AuditRepairFixtures.writeProbe(storage, observer: observer)
        #expect(after == before, "a refused repair must not write; \(before) became \(after)")

        observer.close()
        await storage.close()
    }

    @Test(arguments: AuditRepairFixtures.badPackedCases)
    func push1_bad_packed_refuses_before_legacy_mutation(_ packedCase: AuditRepairFixtures.NonIntegerPackedCase) async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        let bad = AuditRepairFixtures.PushRow(id: UUID(), packedLiteral: packedCase.packedLiteral, split: [:], expected: [])
        let good = AuditRepairFixtures.PushRow(id: UUID(), packedLiteral: "\(AuditRepairFixtures.packedFirst)", split: [:], expected: [])
        try AuditRepairFixtures.buildPushEstate(at: url, split: [], hasReason: false, rows: [bad, good],
                                 packedIndexes: AuditRepairFixtures.packedIndexNames, chronoIndexes: false,
                                 ledger: AuditRepairFixtures.integerZeroLedger)
        let storage = try SQLiteStorage(configuration: AuditRepairFixtures.configuration(url))
        let connection = await storage.backend.connection
        let observer = try SQLiteConnection(url: url, busyTimeout: 5)

        let storedBefore = try AuditRepairFixtures.storedHLCQuote(connection, bad.id)
        #expect(storedBefore == packedCase.storedText,
                "the fixture must store \(packedCase.storedText); it stores \(storedBefore)")
        let columnsBefore = try AuditRepairFixtures.auditColumns(connection)
        let indexesBefore = try AuditRepairFixtures.auditIndexNames(connection)
        let ledgerBefore = try AuditRepairFixtures.ledgerLines(connection)
        let before = try await AuditRepairFixtures.writeProbe(storage, observer: observer)

        let failure = await AuditRepairFixtures.repairFailure(storage, now: AuditRepairFixtures.fixedRepairNow)
        #expect((failure as? StorageError) == .corruptStoredValue(
            table: "_storagekit_audit", column: "hlc", storedText: packedCase.storedText),
                "a bad packed hlc must refuse as the corrupt source; got \(String(describing: failure))")

        #expect(try AuditRepairFixtures.auditColumns(connection) == columnsBefore,
                "the refusal must not add the reason or split columns")
        #expect(try AuditRepairFixtures.auditIndexNames(connection) == indexesBefore,
                "the refusal must not drop the packed indexes")
        #expect(try AuditRepairFixtures.ledgerLines(connection) == ledgerBefore,
                "the refusal must not normalize the ledger")
        let storedAfter = try AuditRepairFixtures.storedHLCQuote(connection, bad.id)
        #expect(storedAfter == packedCase.storedText,
                "the bad packed hlc must be left as it was; it went from \(storedBefore) to \(storedAfter)")
        let after = try await AuditRepairFixtures.writeProbe(storage, observer: observer)
        #expect(after == before, "a refused repair must not write; \(before) became \(after)")

        observer.close()
        await storage.close()
    }
}
