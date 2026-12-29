import ConvergenceKit
import ConvergenceKitCloudKitTestSupport
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite
import SQLCipher
import Testing

@Suite(.scratchDirectory)
struct CloudKitUpgradeTests {
    @Test func belowFloorCloudKitUpgradesThenEnablesSync() async throws {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let url = TestScratch.directory.appendingPathComponent("cloud-upgrade-\(UUID()).sqlite")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5)))
        let owner = OwnerCredentials(ownerIdentifier: "cloud-upgrade")
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        try await EstateFormatStore(storage: storage).stamp(.v1_18, now: now)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner,
                                        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        try await CKSideSchema.ensure(storage: storage)
        var db: OpaquePointer?
        try #require(try SQLiteOpen.sqliteOpenV2(url.path, &db,
            SQLITE_OPEN_READWRITE | SQLITE_OPEN_FULLMUTEX, nil) == SQLITE_OK)
        let connection = try #require(db)
        let result = sqlite3_exec(connection, """
            DROP TABLE _ck_outbound_fence;
            UPDATE _storagekit_migrations SET version = 10 WHERE kit_id = 'ConvergenceKit';
            """, nil, nil, nil)
        sqlite3_close_v2(connection)
        try #require(result == SQLITE_OK)
        #expect(try await storage.currentSchemaVersion(for: "ConvergenceKit") == 10)
        let peerStorage = try await TwoEstateFixture.makeStorage()
        let manifest = SyncManifest(kitID: "GeniusLocusKit", schemaVersion: 1,
                                    zoneIdentifier: "upgrade-test", tables: [])
        let fixture = TwoEstateFixture(storageA: storage, storageB: peerStorage, cloud: CloudZoneFake(),
                                       manifestA: manifest, manifestB: manifest)
        await #expect(throws: SyncError.schemaUpgradeRequired(
            detail: "ensure CloudKit side schema: frozen schema requires migration: ConvergenceKit; run mootx01 upgrade")) {
            try await fixture.setUp()
        }
        let token = mintSchemaUpgradeAdmission()
        let admitted = try await GLKMigrationCatalog.upgradeStorage(storage, admission: token)
        _ = try await GLKMigrationCatalog.continueUpgrade(admitted, kit: kit, handle: handle,
                                                           admission: token, queue: makeInMemoryQueue(), now: now)
        #expect(try await storage.currentSchemaVersion(for: "ConvergenceKit") == 11)
        try await fixture.setUp()
        guard case .enabled(let zone, _, _) = await fixture.engineA.state else {
            Issue.record("CloudKit did not enable")
            return
        }
        #expect(zone == "upgrade-test")
        try await fixture.engineA.disable()
        try await fixture.engineB.disable()
        try await kit.close(handle)
    }
}
