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

// SharedContentMigrationTests: a reclaimPending estate with foreign geometry (reserve=12)
// completes on reclaim. Its file builder and header reader are in SharedContentMigrationTestsSupport+Helpers.swift.

extension SharedContentMigrationTests {
    /// The same `mootx01 upgrade` convergence path as
    /// `preStrandedEstateCompletesOnReclaim` (SharedContentMigrationTests+Reclaim.swift), but on an estate
    /// carrying FOREIGN GEOMETRY (reserved-bytes-per-page = 12, as written by
    /// Apple's SEE-provisioned sqlite3).
    ///
    /// VACUUM fails on foreign geometry with SQLITE_CANTOPEN — "unable to open
    /// database: " with an empty filename. Geometry normalization is wired into
    /// `GLKMigrationCatalog.prepare()` Step 0, but this path never calls
    /// prepare(): `runSharedContentReclaimIfPending` opens the estate and calls
    /// `completeSharedContentReclaim` directly, so the reclaim itself must
    /// normalize the geometry (reserve = 0) and complete in one call.
    ///
    /// That sibling test uses a normal-geometry estate and does not
    /// exercise this path.
    @Test func preStrandedForeignGeometryEstateCompletesOnReclaim() async throws {
        let geoURL = try makeForeignGeometryFile()
        #expect(try reserveBytes(at: geoURL) == 12, "fixture must carry foreign geometry")

        let (kit, handle, _, _, url) = try await makeLegacyEstate(
            drawerContents: ["foreign-geometry reclaim fixture"], at: geoURL)
        defer {
            for suffix in ["", "-wal", "-shm"] {
                try? FileManager.default.removeItem(atPath: url.path + suffix)
            }
        }

        let midResult = try await kit.runSharedContentMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: now)
        #expect(midResult.state == .reclaimPending)
        try await kit.close(handle)
        // Geometry is still foreign — nothing on this path has normalized it.
        #expect(try reserveBytes(at: url) == 12)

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

        #expect(report != nil, "SQLite estate must return a maintenance report")
        #expect(report?.backend == "sqlite")
        #expect(finalState == .complete, "reclaim must complete on a foreign-geometry estate")
        #expect(try reserveBytes(at: url) == 0, "reclaim must leave the estate at reserve=0")
    }
}

#endif
