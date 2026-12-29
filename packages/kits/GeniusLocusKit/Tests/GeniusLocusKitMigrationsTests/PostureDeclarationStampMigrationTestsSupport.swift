import Foundation
@testable import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import Testing

// Shared setup for the PostureDeclarationStampMigrationTests suite: the in-memory and SQLite
// estates and the row readers.

extension PostureDeclarationStampMigrationTests {
    /// An in-memory estate holding one row in a table outside the format stamp
    /// table, so "nothing else is written" is checked against a row the hop
    /// could disturb. `stamp` is written first when it is not nil.
    func estate(stamped stamp: EstateFormatVersion?) async throws -> any Storage {
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.migrate(to: SchemaDeclaration(
            kitID: "PostureStampHopFixture", version: 1,
            tables: [TableDeclaration(
                name: "posture_stamp_hop_fixture",
                columns: [.text("id"), .text("value")], primaryKey: ["id"])]))
        _ = try await storage.rowStore.insert(
            table: "posture_stamp_hop_fixture",
            values: ["id": .text("row-1"), "value": .text("unchanged")])
        if let stamp {
            try await EstateFormatStore(storage: storage).stamp(stamp, now: now)
        }
        return storage
    }

    func rows(_ storage: any Storage, table: String) async throws -> [[String: TypedValue]] {
        try await storage.rowStore.query(
            table: table, where: nil, orderBy: [], limit: nil, offset: nil).map(\.values)
    }

    /// The raw rows of the format stamp table, `updated_at` included: a stamp
    /// rewrite at a later instant changes them, so equality proves no write.
    func stampRows(_ storage: any Storage) async throws -> [[String: TypedValue]] {
        try await rows(storage, table: "glk_estate_format")
    }

    /// A SQLite estate stamped `stamp`, opened through `kit`.
    func sqliteEstate(
        _ kit: GeniusLocusKit, _ url: URL, stamp: EstateFormatVersion
    ) async throws -> (handle: EstateHandle, storage: SQLiteStorage) {
        let owner = OwnerCredentials(ownerIdentifier: "owner-posture-declaration-stamp-hop")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5)))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        try await EstateFormatStore(storage: storage).stamp(stamp, now: now)
        let handle = try await kit.open(storage: storage, owner: owner,
                                        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        return (handle, storage)
    }
}
