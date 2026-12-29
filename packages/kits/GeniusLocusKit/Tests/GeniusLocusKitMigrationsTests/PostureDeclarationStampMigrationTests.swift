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

/// The 1.18 → 1.19 posture-declaration stamp hop, called directly. The hop is
/// stamp-only: a 1.18 stamp becomes 1.19 and nothing else is written; a 1.19
/// stamp is a no-op; any other stamp, or none, is refused before any write. The
/// chain-level gates are in PostureDeclarationStampChainTests.swift. The Rust twin
/// is rust/schema-migrations/tests/posture_declaration_stamp_migration_tests.rs.
@Suite("1.18 → 1.19 posture declaration stamp migration")
struct PostureDeclarationStampMigrationTests {
    let now = Date(timeIntervalSince1970: 1_790_400_000)

    /// The 1.19 format, built from its components so no expectation compares the
    /// constant against itself.
    private let format1_19 = EstateFormatVersion(major: 1, minor: 19)

    @Test("a 1.19 stamp is a no-op and writes nothing")
    func stamp1_19IsANoOp() async throws {
        let storage = try await estate(stamped: format1_19)
        let otherBefore = try await rows(storage, table: "posture_stamp_hop_fixture")
        let stampBefore = try await stampRows(storage)

        let report = try await PostureDeclarationStampMigration.run(
            storage: storage, now: now.addingTimeInterval(60))
        #expect(report == PostureDeclarationStampMigration.Report(stamped: false))
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == format1_19)
        #expect(try await stampRows(storage) == stampBefore, "the stamp row is not rewritten")
        #expect(try await rows(storage, table: "posture_stamp_hop_fixture") == otherBefore)
    }

    @Test("a 1.18 stamp is stamped 1.19 and no other row changes")
    func stamp1_18IsStampedAndNothingElseIsWritten() async throws {
        let storage = try await estate(stamped: .v1_18)
        let otherBefore = try await rows(storage, table: "posture_stamp_hop_fixture")

        let report = try await PostureDeclarationStampMigration.run(
            storage: storage, now: now.addingTimeInterval(60))
        #expect(report == PostureDeclarationStampMigration.Report(stamped: true))
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == format1_19)
        #expect(try await rows(storage, table: "posture_stamp_hop_fixture") == otherBefore,
                "the hop writes only the format stamp")

        let again = try await PostureDeclarationStampMigration.run(
            storage: storage, now: now.addingTimeInterval(120))
        #expect(again == PostureDeclarationStampMigration.Report(stamped: false), "a second run is a no-op")
    }

    @Test("a 1.17 stamp is refused and the estate is unchanged")
    func stamp1_17IsRefused() async throws {
        let storage = try await estate(stamped: .v1_17)
        let otherBefore = try await rows(storage, table: "posture_stamp_hop_fixture")
        let stampBefore = try await stampRows(storage)

        await #expect(throws: PostureDeclarationStampMigrationError.unsupportedFormat(.v1_17)) {
            try await PostureDeclarationStampMigration.run(storage: storage, now: now.addingTimeInterval(60))
        }
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .v1_17)
        #expect(try await stampRows(storage) == stampBefore, "the stamp row is not rewritten")
        #expect(try await rows(storage, table: "posture_stamp_hop_fixture") == otherBefore)
    }

    @Test("a later stamp is refused and the estate is unchanged")
    func laterStampIsRefused() async throws {
        let later = EstateFormatVersion(major: 1, minor: 20)
        let storage = try await estate(stamped: later)
        let stampBefore = try await stampRows(storage)

        await #expect(throws: PostureDeclarationStampMigrationError.unsupportedFormat(later)) {
            try await PostureDeclarationStampMigration.run(storage: storage, now: now.addingTimeInterval(60))
        }
        #expect(try await stampRows(storage) == stampBefore, "the stamp row is not rewritten")
    }

    @Test("no stamp is refused and no stamp is written")
    func noStampIsRefused() async throws {
        let storage = try await estate(stamped: nil)
        let otherBefore = try await rows(storage, table: "posture_stamp_hop_fixture")

        await #expect(throws: PostureDeclarationStampMigrationError.unsupportedFormat(nil)) {
            try await PostureDeclarationStampMigration.run(storage: storage, now: now)
        }
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == nil)
        #expect(try await rows(storage, table: "posture_stamp_hop_fixture") == otherBefore)
    }

    /// The catalog reports a data conversion only when one ran: a 1.18 estate
    /// takes the stamp hop alone and reports `migrated` false, while a 1.17
    /// estate also runs the tombstone hop and reports it true.
    @Test("the catalog reports migrated false for a stamp-only upgrade and true when an earlier hop ran",
          arguments: [(EstateFormatVersion.v1_18, false), (EstateFormatVersion.v1_17, true)])
    func catalogMigratedFlagFollowsDataHops(stamp: EstateFormatVersion, migrated: Bool) async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let kit = GeniusLocusKit()
        let (handle, storage) = try await sqliteEstate(
            kit, directory.appendingPathComponent("estate.sqlite"), stamp: stamp)

        let preparation = try await GLKMigrationCatalog.upgrade(
            kit: kit, handle: handle, admission: mintSchemaUpgradeAdmission(), queue: makeInMemoryQueue(), now: now.addingTimeInterval(60))
        #expect(preparation.format == .current)
        #expect(preparation.migrated == migrated, "\(stamp)")

        try await kit.close(handle)
        await storage.close()
    }
}
