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

    @Test(arguments: AuditRepairFixtures.EpochGateCase.all)
    func nowCanonicalEpochRefusesBeforeMutation(_ gate: AuditRepairFixtures.EpochGateCase) async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        let storage: SQLiteStorage
        switch gate.estate {
        case .damaged:
            try AuditRepairFixtures.buildPushEstate(at: url, split: [], hasReason: false,
                                     rows: AuditRepairFixtures.pushRows(AuditRepairFixtures.SplitLayout(missing: AuditRepairFixtures.splitColumnNames)),
                                     packedIndexes: AuditRepairFixtures.packedIndexNames, chronoIndexes: false,
                                     ledger: AuditRepairFixtures.timestampLedger)
            storage = try SQLiteStorage(configuration: AuditRepairFixtures.configuration(url))
        case .healthy:
            storage = try SQLiteStorage(configuration: AuditRepairFixtures.configuration(url))
            try await storage.open(schema: SchemaDeclaration(kitID: "AuditChronologyRepair", version: 1, tables: []))
            let database = await storage.backend.connection
            try database.exec("DELETE FROM _storagekit_migrations WHERE kit_id = 'persistence-kit-layout'")
            let row = UUID()
            for stamp in [
                HLC(physicalTime: 0, logicalCount: 2, nodeID: 1),
                HLC(physicalTime: 1_700_000_000_000_000, logicalCount: Int32.max, nodeID: Int32.max),
            ] {
                try await storage.auditLog.append(AuditRepairFixtures.auditEvent(row: row, hlc: stamp))
            }
        }
        let connection = await storage.backend.connection
        let observer = try SQLiteConnection(url: url, busyTimeout: 5)
        #expect(ISO8601.string(from: gate.now) == "1970-01-01T00:00:00.000Z",
                "\(gate.name): the instant must format to the epoch sentinel; got \(ISO8601.string(from: gate.now))")

        let schemaBefore = try AuditRepairFixtures.schemaObjects(connection)
        let rowsBefore = try AuditRepairFixtures.textRows(connection, AuditRepairFixtures.auditRowsSQL)
        let ledgerBefore = try AuditRepairFixtures.ledgerLines(connection)
        let bytesBefore = AuditRepairFixtures.fileBytes(url)
        let before = try await AuditRepairFixtures.writeProbe(storage, observer: observer)

        let failure = await AuditRepairFixtures.repairFailure(storage, now: gate.now)
        #expect((failure as? StorageError) == .invalidConfiguration(
            reason: "audit chronology repair now must not format to the epoch sentinel"),
                "\(gate.name): the epoch instant must refuse with the exact invalidConfiguration; got \(String(describing: failure))")

        let after = try await AuditRepairFixtures.writeProbe(storage, observer: observer)
        #expect(after == before, "\(gate.name): a refused repair must not write; \(before) became \(after)")
        #expect(try AuditRepairFixtures.schemaObjects(connection) == schemaBefore,
                "\(gate.name): a refused repair must not change any schema object")
        #expect(try AuditRepairFixtures.textRows(connection, AuditRepairFixtures.auditRowsSQL) == rowsBefore,
                "\(gate.name): a refused repair must not change any row")
        #expect(try AuditRepairFixtures.ledgerLines(connection) == ledgerBefore,
                "\(gate.name): a refused repair must leave the ledger as it was")
        #expect(AuditRepairFixtures.fileBytes(url) == bytesBefore,
                "\(gate.name): a refused repair must not write the estate file")

        observer.close()
        await storage.close()
    }

    @Test func push1_absent_ledger_stays_absent() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        try AuditRepairFixtures.buildPushEstate(at: url, split: [], hasReason: false,
                                 rows: AuditRepairFixtures.pushRows(AuditRepairFixtures.SplitLayout(missing: AuditRepairFixtures.splitColumnNames)),
                                 packedIndexes: AuditRepairFixtures.packedIndexNames, chronoIndexes: false)
        let storage = try SQLiteStorage(configuration: AuditRepairFixtures.configuration(url))
        let connection = await storage.backend.connection

        let outcome = await AuditRepairFixtures.repairOutcome(storage, now: AuditRepairFixtures.fixedRepairNow)
        #expect((try? outcome.get()) != nil, "a legacy estate without a ledger must repair; got \(outcome)")
        let columns = try AuditRepairFixtures.auditColumns(connection)
        #expect(columns.contains("physical_time"), "the repair must add the split columns; columns are \(columns)")
        let ledgerTables = try AuditRepairFixtures.scalarValue(
            connection, "SELECT COUNT(*) FROM sqlite_master WHERE name = '_storagekit_migrations'")
        #expect(ledgerTables == 0, "the repair must not create the migration ledger; \(ledgerTables) exist")

        await storage.close()
    }

    @Test(arguments: AuditRepairFixtures.AbortSite.all)
    func push1_failure_rolls_back_all_legacy_steps(_ site: AuditRepairFixtures.AbortSite) async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        try AuditRepairFixtures.buildPushEstate(at: url, split: [], hasReason: false,
                                 rows: AuditRepairFixtures.pushRows(AuditRepairFixtures.SplitLayout(missing: AuditRepairFixtures.splitColumnNames)),
                                 packedIndexes: AuditRepairFixtures.packedIndexNames, chronoIndexes: false,
                                 ledger: AuditRepairFixtures.integerZeroLedger)
        let storage = try SQLiteStorage(configuration: AuditRepairFixtures.configuration(url))
        let connection = await storage.backend.connection
        let observer = try SQLiteConnection(url: url, busyTimeout: 5)
        try connection.exec("""
            CREATE TRIGGER "pk_push1_forced_abort" BEFORE UPDATE ON "\(site.table)"
            BEGIN SELECT RAISE(ABORT, '\(site.message)'); END
            """)

        let columnsBefore = try AuditRepairFixtures.auditColumns(connection)
        let indexesBefore = try AuditRepairFixtures.auditIndexNames(connection)
        let ledgerBefore = try AuditRepairFixtures.ledgerLines(connection)
        let schemaBefore = try AuditRepairFixtures.schemaObjects(connection)
        let before = try await AuditRepairFixtures.writeProbe(storage, observer: observer)

        let failure = await AuditRepairFixtures.repairFailure(storage, now: AuditRepairFixtures.fixedRepairNow)
        if case let .backendError(underlying)? = failure as? StorageError {
            #expect(underlying.hasSuffix(": \(site.message)"),
                    "the abort trigger on \(site.table) must propagate after the legacy steps; got \(underlying)")
        } else {
            Issue.record("the abort trigger must propagate backendError; got \(String(describing: failure))")
        }

        #expect(try AuditRepairFixtures.auditColumns(connection) == columnsBefore,
                "the added columns must roll back to \(columnsBefore)")
        #expect(try AuditRepairFixtures.auditIndexNames(connection) == indexesBefore,
                "the dropped packed indexes must roll back")
        #expect(try AuditRepairFixtures.ledgerLines(connection) == ledgerBefore, "the ledger rewrite must roll back")
        let schemaAfter = try AuditRepairFixtures.schemaObjects(connection)
        #expect(schemaAfter == schemaBefore, "every schema object must roll back; got \(schemaAfter)")
        let after = try await AuditRepairFixtures.writeProbe(storage, observer: observer)
        #expect(after.dataVersion == before.dataVersion && after.schemaVersion == before.schemaVersion,
                "a rolled-back repair must commit nothing; \(before) became \(after)")

        observer.close()
        await storage.close()
    }
}
