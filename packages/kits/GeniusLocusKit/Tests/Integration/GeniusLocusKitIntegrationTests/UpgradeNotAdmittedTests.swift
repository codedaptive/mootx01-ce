import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite
import Testing

@Suite(.scratchDirectory)
struct UpgradeNotAdmittedTests {
    @Test func upgradeStorageWithoutAdmissionLeavesSqliteBytesUnchanged() async throws {
        let url = TestScratch.directory.appendingPathComponent("upgrade-not-admitted-\(UUID().uuidString).sqlite")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5)) )
        try await EstateFormatStore(storage: storage).stamp(.v1_18, now: Date(timeIntervalSince1970: 0))
        let before = estateBytes(at: url)
        let error = try await #require(throws: SchemaUpgradeNotAdmitted.self) {
            try await GLKMigrationCatalog.upgradeStorage(storage, admission: nil)
        }
        #expect(error.description.contains("mootx01 upgrade"))
        #expect(estateBytes(at: url) == before)
        await storage.close()
    }
}
