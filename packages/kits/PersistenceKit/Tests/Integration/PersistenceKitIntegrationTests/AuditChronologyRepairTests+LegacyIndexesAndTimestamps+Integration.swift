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
    @Test(arguments: AuditRepairFixtures.PushIndexCase.all)
    func push1_reason_and_packed_indexes_are_idempotent(_ indexCase: AuditRepairFixtures.PushIndexCase) async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        try AuditRepairFixtures.buildPushEstate(at: url, split: AuditRepairFixtures.splitColumnNames, hasReason: indexCase.hasReason,
                                 rows: AuditRepairFixtures.pushRows(AuditRepairFixtures.SplitLayout(missing: [])),
                                 packedIndexes: indexCase.packedIndexes, chronoIndexes: true)
        let storage = try SQLiteStorage(configuration: AuditRepairFixtures.configuration(url))
        let connection = await storage.backend.connection
        let observer = try SQLiteConnection(url: url, busyTimeout: 5)

        let first = await AuditRepairFixtures.repairOutcome(storage, now: AuditRepairFixtures.fixedRepairNow)
        let firstReport = try? first.get()
        #expect(firstReport != nil, "\(indexCase) must repair, not refuse; got \(first)")
        #expect(firstReport?.rowsRepaired == 0 && firstReport?.rebuiltIndexes.isEmpty == true,
                "\(indexCase): the report names no row and no packed index; got \(first)")

        let columns = try AuditRepairFixtures.auditColumns(connection)
        #expect(columns.contains("reason"), "\(indexCase): the reason column must exist after repair; columns are \(columns)")
        let indexes = try AuditRepairFixtures.auditIndexNames(connection)
        for name in AuditRepairFixtures.packedIndexNames {
            #expect(indexes.contains(name) == false, "\(indexCase): packed index \(name) must be dropped; indexes are \(indexes)")
        }

        let before = try await AuditRepairFixtures.writeProbe(storage, observer: observer)
        let second = await AuditRepairFixtures.repairOutcome(storage, now: AuditRepairFixtures.fixedRepairNow)
        let secondReport = try? second.get()
        #expect(secondReport?.rowsRepaired == 0 && secondReport?.rebuiltIndexes.isEmpty == true,
                "\(indexCase): a repeated repair reports nothing; got \(second)")
        let after = try await AuditRepairFixtures.writeProbe(storage, observer: observer)
        #expect(after == before, "\(indexCase): a repeated repair must write nothing; \(before) became \(after)")

        observer.close()
        await storage.close()
    }
}
