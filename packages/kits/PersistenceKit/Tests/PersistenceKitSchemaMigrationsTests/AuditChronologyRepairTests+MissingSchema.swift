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
    @Test func auditViewRefusesAsMissingTableBeforeAnyWrite() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        try AuditRepairFixtures.buildAuditViewEstate(at: url)
        let storage = try SQLiteStorage(configuration: AuditRepairFixtures.configuration(url))
        let connection = await storage.backend.connection
        let observer = try SQLiteConnection(url: url, busyTimeout: 5)

        let kindBefore = try AuditRepairFixtures.textRows(connection, "SELECT type FROM sqlite_master WHERE name = '_storagekit_audit'")
        #expect(kindBefore == ["view"], "the fixture must present _storagekit_audit as a view; got \(kindBefore)")
        let objectsBefore = try AuditRepairFixtures.textRows(connection, "SELECT name FROM sqlite_master ORDER BY name")
        let before = try await AuditRepairFixtures.writeProbe(storage, observer: observer)

        let failure = await AuditRepairFixtures.repairFailure(storage, now: AuditRepairFixtures.fixedRepairNow)
        #expect((failure as? StorageError) == .invalidQuery(detail: "missing audit table _storagekit_audit"),
                "a view named _storagekit_audit must refuse as a missing table; got \(String(describing: failure))")

        let objectsAfter = try AuditRepairFixtures.textRows(connection, "SELECT name FROM sqlite_master ORDER BY name")
        #expect(objectsAfter == objectsBefore,
                "the refusal must not create or drop schema objects; \(objectsBefore) became \(objectsAfter)")
        let after = try await AuditRepairFixtures.writeProbe(storage, observer: observer)
        #expect(after == before, "a refused repair must not write; \(before) became \(after)")

        observer.close()
        await storage.close()
    }

    @Test func missingRequiredColumnsRefuseBeforeAnyWrite() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        try AuditRepairFixtures.buildPushEstate(at: url, split: [], hasReason: false, omit: "row_id", rows: [],
                                 packedIndexes: [], chronoIndexes: false)
        let storage = try SQLiteStorage(configuration: AuditRepairFixtures.configuration(url))
        let connection = await storage.backend.connection
        let observer = try SQLiteConnection(url: url, busyTimeout: 5)

        let columnsBefore = try AuditRepairFixtures.auditColumns(connection)
        #expect(columnsBefore.contains("row_id") == false,
                "the fixture must lack row_id; it has \(columnsBefore)")
        let before = try await AuditRepairFixtures.writeProbe(storage, observer: observer)

        let failure = await AuditRepairFixtures.repairFailure(storage, now: AuditRepairFixtures.fixedRepairNow)
        if case let .invalidQuery(detail)? = failure as? StorageError {
            #expect(detail.contains("_storagekit_audit"),
                    "the refusal must name the audit table; got \(detail)")
            #expect(detail.contains("row_id"),
                    "the refusal must name the missing invariant column row_id; got \(detail)")
            for column in ["physical_time", "logical_count", "node_id"] {
                #expect(detail.contains(column) == false,
                        "the refusal must not name the chronological column \(column), which the repair adds; got \(detail)")
            }
        } else {
            Issue.record("a missing invariant column must refuse with invalidQuery; got \(String(describing: failure))")
        }

        let columnsAfter = try AuditRepairFixtures.auditColumns(connection)
        #expect(columnsAfter == columnsBefore,
                "the refusal must not add columns; \(columnsBefore) became \(columnsAfter)")
        let indexCount = try AuditRepairFixtures.scalarValue(
            connection,
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'index' AND name IN ('\(AuditRepairFixtures.chronoIndexName)', '\(AuditRepairFixtures.rowChronoIndexName)')")
        #expect(indexCount == 0, "the refusal must not create chronological indexes; \(indexCount) exist")
        let after = try await AuditRepairFixtures.writeProbe(storage, observer: observer)
        #expect(after == before, "a refused repair must not write; \(before) became \(after)")

        observer.close()
        await storage.close()
    }
}
