import CorpusKit
import Foundation
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitInMemory
import PersistenceKitSQLite
import Testing

/// The 1.17 → 1.18 tombstone shared-rows hop. A tombstone CorpusKit wrote
/// before it recorded bit 16 gains the bit, so CorpusKit's release sweep, which
/// reads `sharedRowsRetainedContentIDs()`, deletes whatever shared-family rows
/// the removal kept. The Rust twin is
/// rust/schema-migrations/tests/tombstone_shared_rows_migration_tests.rs.
@Suite("1.17 → 1.18 tombstone shared-rows migration")
struct TombstoneSharedRowsMigrationTests {
    private let now = Date(timeIntervalSince1970: 1_790_400_000)

    /// An in-memory estate at `format` holding one live row, one tombstone
    /// written without bit 16 (`legacy`) and one written with it (`marked`).
    private func estate(at format: EstateFormatVersion) async throws -> (any Storage, CorpusIndexStateStore) {
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.migrate(to: CorpusIndexStateStore.schemaDeclaration)
        try await EstateFormatStore(storage: storage).stamp(format, now: now)
        let indexState = CorpusIndexStateStore(storage: storage)
        for id in ["live", "legacy", "marked"] {
            try await indexState.advance(CorpusIndexState(
                contentID: id, revision: 3, digest: "digest-\(id)", indexVersion: 1,
                appliedCursor: "cursor-\(id)", updatedAt: now))
        }
        try await indexState.softRemove(contentID: "legacy", now: now, sharedRowsRetained: false)
        try await indexState.softRemove(contentID: "marked", now: now, sharedRowsRetained: true)
        return (storage, indexState)
    }

    @Test("a tombstone without bit 16 gains it; other rows are untouched; 1.18 is stamped")
    func marksLegacyTombstones() async throws {
        let (storage, indexState) = try await estate(at: .v1_17)
        let live = try await indexState.state(for: "live")
        let marked = try await indexState.state(for: "marked")
        #expect(try await indexState.sharedRowsRetainedContentIDs() == ["marked"])

        let later = now.addingTimeInterval(60)
        let report = try await TombstoneSharedRowsMigration.run(storage: storage, admission: mintSchemaUpgradeAdmission(), now: later)
        #expect(report.marked == 1)
        let legacy = try #require(try await indexState.state(for: "legacy"))
        #expect(legacy.isRemoved && legacy.isSharedRowsRetained)
        #expect(legacy.appliedCursor == "cursor-legacy", "the applied cursor is kept")
        #expect(try await indexState.state(for: "live") == live, "a live row is not written")
        #expect(try await indexState.state(for: "marked") == marked, "a marked tombstone is not written")
        #expect(try await indexState.sharedRowsRetainedContentIDs() == ["legacy", "marked"],
                "the release sweep now reads the legacy tombstone")
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .v1_18)

        let again = try await TombstoneSharedRowsMigration.run(storage: storage, admission: mintSchemaUpgradeAdmission(), now: later.addingTimeInterval(1))
        #expect(again.marked == 0, "a 1.18 stamp is a no-op")
        #expect(try await indexState.state(for: "legacy") == legacy)
    }

    @Test("any other stamp is refused before a write")
    func refusesOtherStamps() async throws {
        for stamp in [EstateFormatVersion.v1_16, EstateFormatVersion(major: 1, minor: 20)] {
            let (storage, indexState) = try await estate(at: stamp)
            let before = try await indexState.allStates()
            await #expect(throws: TombstoneSharedRowsMigration.Error.unsupportedFormat(stamp)) {
                try await TombstoneSharedRowsMigration.run(storage: storage, admission: mintSchemaUpgradeAdmission(), now: now)
            }
            #expect(try await indexState.allStates() == before, "\(stamp): no row is written")
            #expect(try await EstateFormatStore(storage: storage).readIfPresent() == stamp)
        }
    }

    @Test("the current format is 1.19, the posture declaration stamp layout")
    func currentFormat() {
        #expect(EstateFormatVersion.current == EstateFormatVersion(major: 1, minor: 19))
    }

    /// A format-1.17 SQLite estate opened through `kit`, holding the same three
    /// rows as `estate(at:)`: `legacy` (removed, no bit 16), `marked` (removed,
    /// bit 16) and `live`. The estate is created and stamped the way the grant
    /// wire-form chain test creates its 1.16 estate, then opened.
    private func sqliteEstate(_ kit: GeniusLocusKit, _ url: URL) async throws -> (handle: EstateHandle, storage: SQLiteStorage) {
        let owner = OwnerCredentials(ownerIdentifier: "owner-tombstone-shared-rows-hop")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5)))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        try await storage.migrate(to: CorpusIndexStateStore.schemaDeclaration)
        let indexState = CorpusIndexStateStore(storage: storage)
        for id in ["live", "legacy", "marked"] {
            try await indexState.advance(CorpusIndexState(
                contentID: id, revision: 3, digest: "digest-\(id)", indexVersion: 1,
                appliedCursor: "cursor-\(id)", updatedAt: now))
        }
        try await indexState.softRemove(contentID: "legacy", now: now, sharedRowsRetained: false)
        try await indexState.softRemove(contentID: "marked", now: now, sharedRowsRetained: true)
        try await EstateFormatStore(storage: storage).stamp(.v1_17, now: now)
        let handle = try await kit.open(storage: storage, owner: owner,
                                        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        return (handle, storage)
    }

    /// The catalog's offline upgrade runs the hop on a real 1.17 estate: the
    /// legacy tombstone gains bit 16 (bitmap 65537 = removed | shared rows
    /// retained), the live row is not written, and the estate ends at the
    /// current format, 1.19, because the stamp hop follows the tombstone hop.
    @Test("the catalog runs the hop on a 1.17 SQLite estate: legacy tombstone gains bit 16, live row untouched, 1.19 stamped")
    func catalogUpgradeMarksLegacyTombstone() async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let kit = GeniusLocusKit()
        let (handle, storage) = try await sqliteEstate(kit, directory.appendingPathComponent("estate.sqlite"))
        let indexState = CorpusIndexStateStore(storage: storage)
        let live = try #require(try await indexState.state(for: "live"))

        let preparation = try await GLKMigrationCatalog.upgrade(
            kit: kit, handle: handle, admission: mintSchemaUpgradeAdmission(), queue: makeInMemoryQueue(), now: now.addingTimeInterval(60))
        #expect(preparation.format == EstateFormatVersion(major: 1, minor: 19))
        let legacy = try #require(try await indexState.state(for: "legacy"))
        #expect(legacy.operationalBitmap == 65_537,
                "the legacy tombstone gains bit 16 beside bit 0 (removed)")
        #expect(legacy.appliedCursor == "cursor-legacy", "the applied cursor is kept")
        #expect(try await indexState.state(for: "live") == live, "the live row is not written")
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == EstateFormatVersion(major: 1, minor: 19))

        try await kit.close(handle)
        await storage.close()
    }
}
