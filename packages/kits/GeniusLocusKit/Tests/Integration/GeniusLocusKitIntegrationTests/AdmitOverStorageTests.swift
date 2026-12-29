import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite
import SQLCipher
import Testing

@Suite(.scratchDirectory)
struct AdmitOverStorageTests {
    @Test(arguments: [
        (EstateFormatVersion(major: 9, minor: 0),
         GLKMigrationCatalogError.unsupportedFuture(found: EstateFormatVersion(major: 9, minor: 0), current: .current)),
        (EstateFormatVersion(major: 0, minor: 9),
         GLKMigrationCatalogError.belowCompiledFloor(found: EstateFormatVersion(major: 0, minor: 9),
                                                     floor: EstateFormatVersion(major: 1, minor: 0))),
    ])
    func refusesWithoutWriting(row: (EstateFormatVersion, GLKMigrationCatalogError)) async throws {
        let url = TestScratch.directory.appendingPathComponent("admit-\(UUID().uuidString).sqlite")
        let configuration = EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5))
        let seeded = try SQLiteStorage(configuration: configuration)
        try await seeded.open(schema: EstateFormatStore.schemaDeclaration)
        try await EstateFormatStore(storage: seeded).stamp(row.0, now: Date(timeIntervalSince1970: 0))

        let before = estateBytes(at: url)
        await #expect(throws: row.1) {
            try await GLKMigrationCatalog.upgradeStorage(seeded, admission: mintSchemaUpgradeAdmission())
        }
        #expect(estateBytes(at: url) == before)
        await seeded.close()
    }
}
