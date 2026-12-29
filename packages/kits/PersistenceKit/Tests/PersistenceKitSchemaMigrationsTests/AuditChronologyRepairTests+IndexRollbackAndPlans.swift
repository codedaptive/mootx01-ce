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
    @Test func explainPinsCoveringIndexScansForBothChronologicalProjections() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        _ = try AuditRepairFixtures.buildHistoricalEstate(at: url)
        let storage = try SQLiteStorage(configuration: AuditRepairFixtures.configuration(url))
        _ = try await repairAuditChronology(of: storage, admission: mintSchemaUpgradeAdmission(), now: AuditRepairFixtures.fixedRepairNow)
        let connection = await storage.backend.connection

        for index in AuditRepairFixtures.chronoIndexNames {
            let plan = try AuditRepairFixtures.planDetails(connection, AuditRepairFixtures.indexedSelect(index))
            let covering = plan.contains { $0.contains("COVERING INDEX \(index)") }
            #expect(covering, "the projection must scan \(index) as a COVERING INDEX; plan: \(plan)")
        }

        await storage.close()
    }
}
