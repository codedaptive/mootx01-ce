import Foundation
import Testing
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite
import SQLCipher
@testable import GeniusLocusKit

@Suite(.serialized, .scratchDirectory)
struct UpgradeWithoutLayoutRowTests {
    @Test func onlinePrepareWithoutLayoutLedgerRow() async throws {
        let (kit, handle, _, url) = try await layoutlessEstate()
        await #expect(throws: GLKMigrationCatalogError.migrationRequired(
            cause: .storageLayout(stored: 0, required: 1))) {
            try await GLKMigrationCatalog.prepare(kit: kit, handle: handle, now: factOffNow)
        }
        #expect(try layoutRowCount(url) == 0)
    }

    @Test func upgradeEstateReachesCurrentAndOnlineAdmitsIt() async throws {
        let (kit, handle, storage, url) = try await layoutlessEstate()
        let upgraded = try await GLKMigrationCatalog.upgrade(
            kit: kit, handle: handle, admission: mintSchemaUpgradeAdmission(), queue: makeInMemoryQueue(), now: factOffNow)
        #expect(upgraded.format == .current)
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .current)
        #expect(try layoutRowCount(url) == 1)
        let prepared = try await GLKMigrationCatalog.prepare(kit: kit, handle: handle, now: factOffNow)
        #expect(prepared.format == .current)
    }

    private func layoutlessEstate() async throws -> (GeniusLocusKit, EstateHandle, SQLiteStorage, URL) {
        let url = TestScratch.directory.appendingPathComponent("layoutless-\(UUID()).sqlite")
        let configuration = EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5))
        let storage = try SQLiteStorage(configuration: configuration)
        let owner = OwnerCredentials(ownerIdentifier: "layoutless")
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: factOffNow)
        try await EstateFormatStore(storage: storage).stamp(.v1_7, now: factOffNow)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner,
                                        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: factOffNow)
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .v1_7)
        var db: OpaquePointer?
        try #require(try SQLiteOpen.sqliteOpenV2(url.path, &db,
            SQLITE_OPEN_READWRITE | SQLITE_OPEN_FULLMUTEX, nil) == SQLITE_OK)
        let connection = try #require(db)
        defer { sqlite3_close_v2(connection) }
        try #require(sqlite3_exec(connection,
            "DELETE FROM _storagekit_migrations WHERE kit_id = 'persistence-kit-layout'",
            nil, nil, nil) == SQLITE_OK)
        #expect(try layoutRowCount(url) == 0)
        return (kit, handle, storage, url)
    }

    private func layoutRowCount(_ url: URL) throws -> Int32 {
        var db: OpaquePointer?
        try #require(try SQLiteOpen.sqliteOpenV2(url.path, &db,
            SQLITE_OPEN_READWRITE | SQLITE_OPEN_FULLMUTEX, nil) == SQLITE_OK)
        let connection = try #require(db)
        defer { sqlite3_close_v2(connection) }
        var statement: OpaquePointer?
        try #require(sqlite3_prepare_v2(connection,
            "SELECT COUNT(*) FROM _storagekit_migrations WHERE kit_id = 'persistence-kit-layout'",
            -1, &statement, nil) == SQLITE_OK)
        let query = try #require(statement)
        defer { sqlite3_finalize(query) }
        try #require(sqlite3_step(query) == SQLITE_ROW)
        return sqlite3_column_int(query, 0)
    }
}
