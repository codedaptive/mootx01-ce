@testable import PersistenceKitSchemaMigrationsTestSupport
import Foundation
import PersistenceKit
import PersistenceKitSchemaMigrations
@testable import PersistenceKitSQLite
import PersistenceKitSQLiteTestSupport
import PersistenceKitTestSupport
import Testing

extension AuditChronologyRepairTests {
    @Test(arguments: [false, true])
    func refusesWithoutAdmission(repair: Bool) async throws {
        let url = PersistenceScratchDirectory.url("not-admitted.sqlite")
        try SQLiteLayoutFixtures.buildOldLayout(at: url, layoutRow: nil, shape: .longNames)
        let storage = try makePlaintextSQLiteStorage(url)
        let main = try mainFileBytes(url)
        let wal = try walFileBytes(url)
        let error = await #expect(throws: SchemaUpgradeNotAdmitted.self) {
            if repair {
                _ = try await repairAuditChronology(of: storage, admission: nil, now: AuditRepairFixtures.fixedRepairNow)
            } else {
                _ = try await upgradeStorageLayout(of: storage, admission: nil)
            }
        }
        #expect(error?.description.contains("run mootx01 upgrade") == true)
        #expect(try mainFileBytes(url) == main)
        #expect(try walFileBytes(url) == wal)
        await storage.close()
    }

    @Test func repairBeforeActivationIsRefused() async throws {
        let url = PersistenceScratchDirectory.url("not-activated.sqlite")
        try SQLiteLayoutFixtures.buildOldLayout(at: url, layoutRow: nil, shape: .shortNames)
        let before = try mainFileBytes(url)
        let storage = try #require(try SQLiteStorage.admit(configuration: AuditRepairFixtures.configuration(url)))
        let error = await #expect(throws: StorageError.self) {
            _ = try await repairAuditChronology(of: storage, admission: mintSchemaUpgradeAdmission(), now: AuditRepairFixtures.fixedRepairNow)
        }
        guard case .backendError(let reason) = error else {
            Issue.record("Expected an activation refusal")
            await storage.close()
            return
        }
        #expect(reason.contains("admitted storage is not activated"))
        await storage.close()
        #expect(try mainFileBytes(url) == before)
    }
}
