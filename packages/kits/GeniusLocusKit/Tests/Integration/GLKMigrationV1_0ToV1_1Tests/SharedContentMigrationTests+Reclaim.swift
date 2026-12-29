#if GLK_MIGRATION_V1_0_TO_V1_1

import Testing
import Foundation
import PersistenceKitSchemaMigrations
import CorpusKit
import CorpusKitProviders
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import SynapseKit
import EngramLib
import SubstrateTypes
@testable import GeniusLocusKitSchemaMigrations
import SQLCipher
@testable import GeniusLocusKit

// SharedContentMigrationTests: reclaim compacts a large inventory before VACUUM, and an estate
// stranded in reclaimPending completes on the next upgrade pass.

extension SharedContentMigrationTests {
    /// An estate stranded in `reclaimPending` — migration ran to completion
    /// but WAL checkpoint + VACUUM was interrupted before the final state
    /// flip — must complete cleanly on the next upgrade pass and settle at
    /// `.complete`. This covers the `mootx01 upgrade` P5 convergence path
    /// (MXE_RC_01: `runSharedContentReclaimIfPending`).
    @Test func preStrandedEstateCompletesOnReclaim() async throws {
        let (kit, handle, _, _, url) = try await makeLegacyEstate(
            drawerContents: ["reclaim-pending fixture"])
        defer { try? FileManager.default.removeItem(at: url) }

        // Advance the migration to reclaimPending, then close — the estate
        // is now stranded exactly as it would be after an interrupted upgrade.
        let midResult = try await kit.runSharedContentMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: now)
        #expect(midResult.state == .reclaimPending)
        try await kit.close(handle)

        // Simulate the next `mootx01 upgrade` run: reopen from SQLite and
        // call the P5 completion hook through a fresh kit instance.
        let freshKit = GeniusLocusKit()
        let freshStorage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
        let freshHandle = try await freshKit.open(
            storage: freshStorage,
            owner: OwnerCredentials(ownerIdentifier: "scm-owner"),
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now
        )
        let report = try await freshKit.completeSharedContentReclaim(
            handle: freshHandle, admission: mintSchemaUpgradeAdmission(), now: now)
        let finalState = try await freshKit.sharedContentMigrationState(
            handle: freshHandle)
        try await freshKit.close(freshHandle)

        // The SQLite backend performed physical maintenance and the migration
        // record must have flipped to complete.
        #expect(report != nil, "SQLite estate must return a maintenance report")
        // Confirm the report is from the SQLite backend (physical maintenance ran).
        #expect(report?.backend == "sqlite")
        #expect(finalState == .complete)
    }

    @Test func reclaimCompactsLargeInventoryBeforeVacuum() async throws {
        let (kit, handle, storage, _, url) = try await makeLegacyEstate(
            drawerContents: ["inventory compaction fixture"])
        defer { try? FileManager.default.removeItem(at: url) }
        _ = try await kit.runSharedContentMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: now)

        // Model the large qualification record without making the fast suite
        // carry the full million-row inventory.
        let store = SharedContentMigrationStore(storage: storage)
        var record = try #require(try await store.load())
        let padding = String(repeating: "x", count: 120)
        record.legacyChunkIDs = (0..<25_000).map {
            String(format: "chunk-%08d-%@", $0, padding)
        }
        record.legacyVectorKeys = (0..<25_000).map {
            String(format: "vector-%08d-%@", $0, padding)
        }
        try await store.save(record, now: now)

        let report = try #require(
            try await kit.completeSharedContentReclaim(handle: handle, admission: mintSchemaUpgradeAdmission(), now: now))
        #expect(report.freelistPagesAfter == 0)
        let completed = try #require(try await store.load())
        #expect(completed.legacyChunkCount == 25_000)
        #expect(completed.legacyVectorKeyCount == 25_000)
        #expect(completed.legacyChunkIDs.isEmpty)
        #expect(completed.legacyVectorKeys.isEmpty)

        // The post-maintenance completion save must not recreate the removed
        // inventory as freelist. This fails when compaction occurs after the
        // VACUUM even though the maintenance report itself said zero.
        let maintenance = try #require(storage as? any StorageMaintenance)
        let remainingReclaimableBytes = try await maintenance.estimatedReclaimableBytes()
        let walURL = URL(fileURLWithPath: url.path + "-wal")
        let walBytes = (try? FileManager.default.attributesOfItem(atPath: walURL.path)[.size]
            as? NSNumber)?.int64Value ?? 0
        #expect(remainingReclaimableBytes == walBytes,
                "post-completion reclaimable bytes must be WAL only, never freelist pages")
    }
}

#endif
