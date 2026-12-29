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
    @Test(arguments: ["induced repair failure", "pk-chrono append-only abort", "pk-chrono UNIQUE abort"])
    func inducedFailureRollsBackTheIndexRebuildAndTheRowUpdates(_ abortMessage: String) async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        let rows = try AuditRepairFixtures.buildHistoricalEstate(at: url)
        let storage = try SQLiteStorage(configuration: AuditRepairFixtures.configuration(url))
        let connection = await storage.backend.connection
        try connection.exec("""
            CREATE TRIGGER "pk_repair_abort" BEFORE UPDATE ON "_storagekit_audit"
            BEGIN SELECT RAISE(ABORT, '\(abortMessage)'); END
            """)
        let observer = try SQLiteConnection(url: url, busyTimeout: 5)

        let chronoBefore = try AuditRepairFixtures.mismatchCount(connection, index: AuditRepairFixtures.chronoIndexName)
        let rowChronoBefore = try AuditRepairFixtures.mismatchCount(connection, index: AuditRepairFixtures.rowChronoIndexName)
        #expect(chronoBefore > 0 && rowChronoBefore > 0,
                "both indexes must be stale before the induced failure; got \(chronoBefore) and \(rowChronoBefore)")
        let integrityBefore = try AuditRepairFixtures.integrityResult(connection)
        let before = try await AuditRepairFixtures.writeProbe(storage, observer: observer)

        let failure = await AuditRepairFixtures.repairFailure(storage, now: AuditRepairFixtures.fixedRepairNow)
        if case let .backendError(underlying)? = failure as? StorageError {
            #expect(underlying.hasSuffix(": \(abortMessage)"),
                    "the pk_repair_abort trigger must propagate \(abortMessage) after the index rebuilds; got \(underlying)")
        } else {
            Issue.record("the abort trigger must propagate backendError; got \(String(describing: failure))")
        }

        let chronoAfter = try AuditRepairFixtures.mismatchCount(connection, index: AuditRepairFixtures.chronoIndexName)
        #expect(chronoAfter == chronoBefore,
                "the chronological index rebuild must roll back; mismatches went from \(chronoBefore) to \(chronoAfter)")
        let rowChronoAfter = try AuditRepairFixtures.mismatchCount(connection, index: AuditRepairFixtures.rowChronoIndexName)
        #expect(rowChronoAfter == rowChronoBefore,
                "the row chronological index rebuild must roll back; mismatches went from \(rowChronoBefore) to \(rowChronoAfter)")
        let integrityAfter = try AuditRepairFixtures.integrityResult(connection)
        #expect(integrityAfter != "ok" && integrityAfter == integrityBefore,
                "the stale state must survive the rollback; integrity went from \(integrityBefore) to \(integrityAfter)")
        for missed in [rows.missedFirst, rows.missedSecond] {
            let split = try AuditRepairFixtures.splitValues(connection, missed)
            #expect(split == [0, 0, 0], "the row UPDATE must roll back; the sentinel reads \(split)")
        }

        let after = try await AuditRepairFixtures.writeProbe(storage, observer: observer)
        #expect(after == before, "a rolled-back repair must leave no write behind; \(before) became \(after)")

        observer.close()
        await storage.close()
    }
}
