import CorpusKit
import Foundation
@testable import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import Testing

// Shared setup for the PostureDeclarationStampChainTests suite: the 1.19 literal, the stamped SQLite
// estate and the every-table row snapshot the G2 gate compares.

/// Each table's rows, keyed by table name. A row is its column values.
typealias TableRowSnapshot = [String: [[String: TypedValue]]]

/// Every table's rows, except the format stamp table. Table names come from
/// `sqlite_master` through the row store, so every table the estate holds is
/// read, including one this file does not name. A failed read throws; it is
/// never read as an empty table.
func tableRows(_ storage: any Storage) async throws -> TableRowSnapshot {
    let tables = try await storage.rowStore.query(
        table: "sqlite_master",
        where: .eq(Column(table: "sqlite_master", name: "type"), .text("table")),
        orderBy: [], limit: nil, offset: nil)
    var snapshot: TableRowSnapshot = [:]
    for table in tables {
        guard case let .text(name)? = table["name"], name != "glk_estate_format" else { continue }
        let rows = try await storage.rowStore.query(
            table: name, where: nil, orderBy: [], limit: nil, offset: nil)
        snapshot[name] = rows.map(\.values)
    }
    return snapshot
}

/// The names of tables whose rows differ between two snapshots, or that exist in
/// only one of them. A table the hop creates or drops is a difference too: the
/// hop writes the format stamp and nothing else.
func changedTables(_ before: TableRowSnapshot, _ after: TableRowSnapshot) -> [String] {
    Set(before.keys).union(after.keys)
        .filter { before[$0] != after[$0] }
        .sorted()
}

extension PostureDeclarationStampChainTests {
    /// The 1.19 format, built from its components rather than read from
    /// `EstateFormatVersion`, so the gates never check the constant against itself.
    /// A member, not a top-level constant: PostureDeclarationStampMigrationTests
    /// declares its own `format1_19` in this test target.
    var format1_19: EstateFormatVersion { EstateFormatVersion(major: 1, minor: 19) }

    /// A SQLite estate with every component, stamped `stamp`, opened through `kit`. It holds one live
    /// corpus index row and one tombstone per entry of `tombstones`. A tombstone's
    /// `sharedRowsRetained` sets bit 16 of its bitmap.
    func openEstate(
        _ kit: GeniusLocusKit,
        at url: URL,
        stamp: EstateFormatVersion,
        tombstones: [(contentID: String, sharedRowsRetained: Bool)]
    ) async throws -> (handle: EstateHandle, storage: SQLiteStorage) {
        let owner = OwnerCredentials(ownerIdentifier: "owner-posture-declaration-stamp-chain")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        try await GeniusLocusKitSchema.openEstateLayout(on: storage)
        let indexState = CorpusIndexStateStore(storage: storage)
        let contentIDs = ["live"] + tombstones.map { $0.contentID }
        for id in contentIDs {
            try await indexState.advance(CorpusIndexState(
                contentID: id, revision: 3, digest: "digest-\(id)", indexVersion: 1,
                appliedCursor: "cursor-\(id)", updatedAt: now))
        }
        for tombstone in tombstones {
            try await indexState.softRemove(
                contentID: tombstone.contentID, now: now,
                sharedRowsRetained: tombstone.sharedRowsRetained)
        }
        try await EstateFormatStore(storage: storage).stamp(stamp, now: now)
        let handle = try await kit.open(storage: storage, owner: owner,
                                        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        return (handle, storage)
    }
}
