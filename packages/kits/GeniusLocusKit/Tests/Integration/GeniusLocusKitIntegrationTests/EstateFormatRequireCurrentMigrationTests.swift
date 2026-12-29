import Foundation
import GeniusLocusKitTestSupport
import Testing
@testable import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite
import SQLCipher

// MARK: - Suite

@Suite("EstateFormatRequireCurrentTests", .scratchDirectory)
struct EstateFormatRequireCurrentTests {
    /// A fixed instant, so no test depends on the wall clock.
    private let now = Date(timeIntervalSince1970: 1_790_400_000)

    @Test("a current 1.19 estate with foreign geometry (reserve=12) is accepted, and the check does not normalize it")
    func currentForeignGeometryIsAcceptedUnnormalized() async throws {
        let url = TestScratch.directory
            .appendingPathComponent("glk-require-current-geometry-\(UUID().uuidString).sqlite3")
        try await makeRawReserveEstate(
            at: url, rowCount: 2,
            owner: OwnerCredentials(ownerIdentifier: "owner-estate-format-require-current-geometry"), now: now)
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
        try await EstateFormatStore(storage: storage).stamp(.current, now: now)
        #expect(try reserveByte(at: url) == 12, "precondition: the fixture carries reserve=12")

        let before = EstateFiles(at: url)
        try await EstateFormatStore(storage: storage).requireCurrent()
        #expect(EstateFiles(at: url) == before, "requireCurrent() changed the estate file or its -wal")
        #expect(try reserveByte(at: url) == 12, "requireCurrent() normalized the reserve away")
        await storage.close()
    }

    @Test("a 1.17 estate is refused before any upgrade and the refusal changes nothing; the retained offline upgrade converts it; the check then passes")
    func explicitUpgradeThenCheckPasses() async throws {
        let url = TestScratch.directory
            .appendingPathComponent("glk-require-current-upgrade-\(UUID().uuidString).sqlite3")
        let owner = OwnerCredentials(ownerIdentifier: "owner-estate-format-require-current-upgrade")
        let kit = GeniusLocusKit()
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        try await EstateFormatStore(storage: storage).stamp(.v1_17, now: now)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)

        let before = EstateFiles(at: url)
        await #expect(throws: EstateFormatError.migrationRequired(
            current: .current, cause: .formatStamp(stored: .v1_17, required: .current))) {
            try await EstateFormatStore(storage: storage).requireCurrent()
        }
        await #expect(throws: GLKMigrationCatalogError.migrationRequired(
            cause: .formatStamp(stored: .v1_17, required: .current))) {
            try await GLKMigrationCatalog.prepare(kit: kit, handle: handle, now: now)
        }
        #expect(EstateFiles(at: url) == before, "the refused checks changed the estate file or its -wal")

        let preparation = try await GLKMigrationCatalog.upgrade(
            kit: kit, handle: handle, admission: mintSchemaUpgradeAdmission(), queue: makeInMemoryQueue(), now: now.addingTimeInterval(60))
        #expect(preparation.format == .current)
        #expect(EstateFiles(at: url) != before, "the retained upgrade converted the estate, so its file must change")

        try await EstateFormatStore(storage: storage).requireCurrent()
        let currentBefore = EstateFiles(at: url)
        #expect(try await GLKMigrationCatalog.prepare(kit: kit, handle: handle, now: now).format == .current)
        #expect(EstateFiles(at: url) == currentBefore)

        try await kit.close(handle)
        await storage.close()
    }
}
