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
    @Test func missingAuditTableRefusesWithoutCreatingIt() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        let storage = try SQLiteStorage(configuration: AuditRepairFixtures.configuration(url))
        let connection = await storage.backend.connection
        let observer = try SQLiteConnection(url: url, busyTimeout: 5)
        let objectsBefore = try AuditRepairFixtures.textRows(connection, "SELECT name FROM sqlite_master ORDER BY name")
        let before = try await AuditRepairFixtures.writeProbe(storage, observer: observer)

        let failure = await AuditRepairFixtures.repairFailure(storage, now: AuditRepairFixtures.fixedRepairNow)
        if case let .invalidQuery(detail)? = failure as? StorageError {
            #expect(detail.contains("_storagekit_audit"),
                    "the refusal must name the missing audit table; got \(detail)")
        } else {
            Issue.record("a missing audit table must refuse with invalidQuery; got \(String(describing: failure))")
        }

        let objectsAfter = try AuditRepairFixtures.textRows(connection, "SELECT name FROM sqlite_master ORDER BY name")
        #expect(objectsAfter == objectsBefore,
                "the refusal must not create schema objects; \(objectsBefore) became \(objectsAfter)")
        let after = try await AuditRepairFixtures.writeProbe(storage, observer: observer)
        #expect(after == before, "a refused repair must not write; \(before) became \(after)")

        observer.close()
        await storage.close()
    }
}
