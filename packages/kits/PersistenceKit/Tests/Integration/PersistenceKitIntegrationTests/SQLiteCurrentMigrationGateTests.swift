import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitSchemaMigrations
import PersistenceKitTestSupport
import Testing

@Suite(.persistenceScratchDirectory)
struct SQLiteCurrentMigrationGateTests: WithIndicesDroppedFixture {
    @Test func upgradeStorageLayoutSQLiteCurrent() async throws {
        let (storage, url) = try Self.makeStorage()
        try await storage.open(schema: Self.schema)
        let main = try Data(contentsOf: url)
        let walURL = URL(fileURLWithPath: url.path + "-wal")
        let wal = try? Data(contentsOf: walURL)
        let report = try await upgradeStorageLayout(of: storage, admission: mintSchemaUpgradeAdmission())
        #expect(report.fromVersion == 1)
        #expect(report.toVersion == 1)
        #expect(report.archivedRelations.isEmpty)
        #expect(try Data(contentsOf: url) == main)
        #expect((try? Data(contentsOf: walURL)) == wal)
        await storage.close()
    }

    @Test func repairAuditChronologySQLiteCurrent() async throws {
        let (storage, url) = try Self.makeStorage()
        try await storage.open(schema: Self.schema)
        let main = try Data(contentsOf: url)
        let walURL = URL(fileURLWithPath: url.path + "-wal")
        let wal = try? Data(contentsOf: walURL)
        let report = try await repairAuditChronology(
            of: storage, admission: mintSchemaUpgradeAdmission(), now: Date(timeIntervalSince1970: 1_700_000_000))
        #expect(report.rowsRepaired == 0)
        #expect(report.rebuiltIndexes.isEmpty)
        #expect(try Data(contentsOf: url) == main)
        #expect((try? Data(contentsOf: walURL)) == wal)
        await storage.close()
    }
}
