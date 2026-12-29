import Foundation
import Testing
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite

@Suite(.scratchDirectory)
struct OnlineOpenLeavesGeometryTests {
    @Test
    func onlinePrepareLeavesGeometryUntilOfflineUpgrade() async throws {
        let now = Date(timeIntervalSince1970: 1_755_000_000)
        let url = TestScratch.directory.appendingPathComponent("estate.sqlite3")
        let owner = OwnerCredentials(ownerIdentifier: "online-geometry-test")
        try await makeRawReserveEstate(at: url, rowCount: 3, owner: owner, now: now)
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
        try await EstateFormatStore(storage: storage).stamp(.current, now: now)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(
            storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)

        #expect(try readReserveBytes(at: url) == 12)
        let before = estateBytes(at: url)
        _ = try await GLKMigrationCatalog.prepare(
            kit: kit, handle: handle, now: now)
        let after = estateBytes(at: url)
        for suffix in ["", "-wal"] {
            #expect(after[suffix] == before[suffix], "estate.sqlite3\(suffix) changed during online prepare")
        }

        try await EstateFormatStore(storage: storage).stamp(.v1_18, now: now)
        _ = try await GLKMigrationCatalog.upgrade(
            kit: kit, handle: handle, admission: mintSchemaUpgradeAdmission(), queue: makeInMemoryQueue(), now: now)
        #expect(try readReserveBytes(at: url) == 0)
        try await kit.close(handle)
    }
}
