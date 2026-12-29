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
    @Test func push1_outer_rollback_restores_all_legacy_steps() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        try AuditRepairFixtures.buildPushEstate(at: url, split: [], hasReason: false,
                                 rows: AuditRepairFixtures.pushRows(AuditRepairFixtures.SplitLayout(missing: AuditRepairFixtures.splitColumnNames)),
                                 packedIndexes: AuditRepairFixtures.packedIndexNames, chronoIndexes: false,
                                 ledger: AuditRepairFixtures.integerZeroLedger)
        let storage = try SQLiteStorage(configuration: AuditRepairFixtures.configuration(url))
        let connection = await storage.backend.connection
        let observer = try SQLiteConnection(url: url, busyTimeout: 5)

        let columnsBefore = try AuditRepairFixtures.auditColumns(connection)
        let indexesBefore = try AuditRepairFixtures.auditIndexNames(connection)
        let ledgerBefore = try AuditRepairFixtures.ledgerLines(connection)
        let before = try await AuditRepairFixtures.writeProbe(storage, observer: observer)

        await #expect(throws: AuditRepairFixtures.PushOuterRollback.self) {
            try await storage.transaction { _ in
                try connection.exec("""
                    INSERT INTO "_storagekit_migrations" ("kit_id", "version", "applied_at")
                    VALUES ('outer_write', 9, '2026-01-02T00:00:00.000Z')
                    """)
                let outcome = await AuditRepairFixtures.repairOutcome(storage, now: AuditRepairFixtures.fixedRepairNow)
                #expect((try? outcome.get()) != nil,
                        "the repair inside a caller transaction must succeed; got \(outcome)")
                let inside = try await AuditRepairFixtures.writeProbe(storage, observer: observer)
                #expect(inside.dataVersion == before.dataVersion && inside.schemaVersion == before.schemaVersion,
                        "the repair must not commit the caller's transaction; \(before) became \(inside)")
                throw AuditRepairFixtures.PushOuterRollback()
            }
        }

        #expect(try AuditRepairFixtures.auditColumns(connection) == columnsBefore,
                "the caller's rollback must undo the added columns")
        #expect(try AuditRepairFixtures.auditIndexNames(connection) == indexesBefore,
                "the caller's rollback must undo the dropped packed indexes")
        #expect(try AuditRepairFixtures.ledgerLines(connection) == ledgerBefore,
                "the caller's rollback must undo the ledger rewrite and the earlier outer write")
        let after = try await AuditRepairFixtures.writeProbe(storage, observer: observer)
        #expect(after.dataVersion == before.dataVersion && after.schemaVersion == before.schemaVersion,
                "a rolled-back caller must leave no commit behind; \(before) became \(after)")

        observer.close()
        await storage.close()
    }

    @Test(arguments: AuditRepairFixtures.PushEstateKind.allCases)
    func push1_repeat_and_healthy_write_nothing(_ kind: AuditRepairFixtures.PushEstateKind) async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        let storage: SQLiteStorage
        switch kind {
        case .legacy:
            try AuditRepairFixtures.buildPushEstate(at: url, split: AuditRepairFixtures.splitColumnNames, hasReason: false,
                                     rows: AuditRepairFixtures.pushRows(AuditRepairFixtures.SplitLayout(missing: [])),
                                     packedIndexes: AuditRepairFixtures.packedIndexNames, chronoIndexes: true,
                                     ledger: AuditRepairFixtures.integerZeroLedger)
            storage = try SQLiteStorage(configuration: AuditRepairFixtures.configuration(url))
        case .healthy:
            storage = try SQLiteStorage(configuration: AuditRepairFixtures.configuration(url))
            try await storage.open(schema: SchemaDeclaration(kitID: "AuditChronologyRepair", version: 1, tables: []))
            let row = UUID()
            let stamps = [
                HLC(physicalTime: 1_700_000_000_000_000, logicalCount: Int32.max, nodeID: Int32.max),
                HLC(physicalTime: 0, logicalCount: 2, nodeID: 1),
                HLC(physicalTime: 0, logicalCount: 0, nodeID: 0),
            ]
            for stamp in stamps {
                try await storage.auditLog.append(AuditRepairFixtures.auditEvent(row: row, hlc: stamp))
            }
        }
        let connection = await storage.backend.connection
        let observer = try SQLiteConnection(url: url, busyTimeout: 5)
        let observers = await storage.backend.observerRegistry
        let registry = try #require(observers, "the storage has no observer registry")
        var changes = registry.registerAllTables().makeAsyncIterator()
        func emittedSinceLastCheck() async -> [String] {
            let marker = UUID()
            registry.notify(TableChange(table: "_storagekit_audit", event: .update, rowKey: marker))
            var emitted: [String] = []
            while let change = await changes.next() {
                if change.rowKey == marker { break }
                emitted.append("\(change.event) on \(change.table)")
            }
            return emitted
        }

        if kind == .legacy {
            let first = await AuditRepairFixtures.repairOutcome(storage, now: AuditRepairFixtures.fixedRepairNow)
            #expect((try? first.get()) != nil, "the legacy estate must repair; got \(first)")
            let columns = try AuditRepairFixtures.auditColumns(connection)
            #expect(columns.contains("reason") && columns.contains("physical_time"),
                    "the first repair must add the reason and split columns; columns are \(columns)")
            let firstEmitted = await emittedSinceLastCheck()
            #expect(firstEmitted.isEmpty, "the first legacy repair must emit no TableChange; got \(firstEmitted)")
        }

        let before = try await AuditRepairFixtures.writeProbe(storage, observer: observer)
        let bytesBefore = AuditRepairFixtures.fileBytes(url)
        let eventsBefore = try AuditRepairFixtures.scalarValue(connection, "SELECT COUNT(*) FROM \"_storagekit_audit\"")

        let outcome = await AuditRepairFixtures.repairOutcome(storage, now: AuditRepairFixtures.fixedRepairNow)
        let report = try? outcome.get()
        #expect(report?.rowsRepaired == 0 && report?.rebuiltIndexes.isEmpty == true,
                "\(kind): a repair that finds nothing to do reports nothing; got \(outcome)")
        let noOpEmitted = await emittedSinceLastCheck()
        #expect(noOpEmitted.isEmpty, "\(kind): a no-op repair must emit no TableChange; got \(noOpEmitted)")
        let after = try await AuditRepairFixtures.writeProbe(storage, observer: observer)
        #expect(after == before, "\(kind): a no-op repair must write no row and no schema; \(before) became \(after)")
        #expect(AuditRepairFixtures.fileBytes(url) == bytesBefore, "\(kind): a no-op repair must not write the estate file")
        let eventsAfter = try AuditRepairFixtures.scalarValue(connection, "SELECT COUNT(*) FROM \"_storagekit_audit\"")
        #expect(eventsAfter == eventsBefore, "\(kind): a no-op repair must add no audit event; \(eventsBefore) became \(eventsAfter)")

        observer.close()
        await storage.close()
    }
}
