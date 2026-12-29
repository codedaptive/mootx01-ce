#if GLK_MIGRATION_V1_0_TO_V1_1

import Testing
import Foundation
import CorpusKit
import CorpusKitProviders
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite
import SynapseKit
import EngramLib
import SubstrateTypes
@testable import GeniusLocusKitSchemaMigrations
import SQLCipher
@testable import GeniusLocusKit

// SharedContentMigrationTests: the retirement keeps the removed-source owner's table and clears
// its rows, and never creates the table when the owner was never installed.

extension SharedContentMigrationTests {
    // MARK: - Removed-source retirement

    /// The retirement keeps the owner's `removed_sources` table, which is outside
    /// the copied-table retirement. The legacySchemaRetired transition clears its
    /// rows while the last committed state is legacyDerivedCleared, before saving
    /// legacySchemaRetired. A fault after that save leaves the table present and
    /// empty at the owner's published ledger version. Resume, rerun, and same-owner
    /// reattachment succeed.
    // slow: SQLite-backed retirement, resumed rebuild and verification, then an idempotent rerun.
    @Test func removed_source_retirement_retains_owner_table_and_clears_rows() async throws {
        let (kit, handle, storage, drawerIDs, url) = try await makeLegacyEstate(
            drawerContents: ["Removed drawer one.", "Removed drawer two."])
        defer { try? FileManager.default.removeItem(at: url) }
        let owner = RemovedSourceStore.schemaDeclaration
        let removed = RemovedSourceStore(storage: storage)
        for id in drawerIDs { try await removed.markRemoved(id, now: now) }
        #expect(try await removed.removedIDs() == Set(drawerIDs))

        await kit._setSharedContentFault(.legacySchemaRetired)
        await #expect(throws: SharedContentMigrationError.self) {
            try await kit.runSharedContentMigration(
                handle: handle, admission: mintSchemaUpgradeAdmission(), now: now, embeddingModels: [.deterministic])
        }
        await kit._setSharedContentFault(nil)

        try #require(try await storage.tableExists("removed_sources"))
        #expect(try await removed.removedIDs().isEmpty)
        #expect(try await storage.currentSchemaVersion(for: owner.kitID) == owner.version)

        let resumed = try await kit.runSharedContentMigration(
            handle: handle, admission: mintSchemaUpgradeAdmission(), now: now, embeddingModels: [.deterministic])
        #expect(resumed.state == .reclaimPending)
        let repeated = try await kit.runSharedContentMigration(
            handle: handle, admission: mintSchemaUpgradeAdmission(), now: now, embeddingModels: [.deterministic])
        #expect(repeated.state == .reclaimPending)
        #expect(try await storage.tableExists("removed_sources"))
        #expect(try await removed.removedIDs().isEmpty)
        #expect(try await storage.currentSchemaVersion(for: owner.kitID) == owner.version)

        try await storage.openExisting(schema: owner)
        #expect(try await removed.removedIDs().isEmpty)
        try await kit.close(handle)
        await storage.close()
    }

    /// On an estate that never installed the owner, the retirement creates neither
    /// the owner's table nor its ledger row: not on the run, not on a rerun, and
    /// not after a reopen.
    @Test func removed_source_retirement_absent_table_is_not_created() async throws {
        let (kit, handle, storage, _, url) = try await makeLegacyEstate(
            drawerContents: ["Absent owner drawer."], installRemovedSourceOwner: false)
        defer { try? FileManager.default.removeItem(at: url) }
        let owner = RemovedSourceStore.schemaDeclaration
        #expect(try await storage.tableExists("removed_sources") == false)
        #expect(try await storage.currentSchemaVersion(for: owner.kitID) == 0)

        let report = try await kit.runSharedContentMigration(
            handle: handle, admission: mintSchemaUpgradeAdmission(), now: now, embeddingModels: [.deterministic])
        #expect(report.state == .reclaimPending)
        #expect(try await storage.tableExists("removed_sources") == false)
        #expect(try await storage.currentSchemaVersion(for: owner.kitID) == 0)

        let rerun = try await kit.runSharedContentMigration(
            handle: handle, admission: mintSchemaUpgradeAdmission(), now: now, embeddingModels: [.deterministic])
        #expect(rerun.state == .reclaimPending)
        #expect(try await storage.tableExists("removed_sources") == false)
        #expect(try await storage.currentSchemaVersion(for: owner.kitID) == 0)

        try await kit.close(handle)
        await storage.close()
        let reopenedStorage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
        let reopenedKit = GeniusLocusKit()
        let reopenedHandle = try await reopenedKit.open(
            storage: reopenedStorage, owner: OwnerCredentials(ownerIdentifier: "scm-owner"),
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        #expect(try await reopenedStorage.tableExists("removed_sources") == false)
        #expect(try await reopenedStorage.currentSchemaVersion(for: owner.kitID) == 0)
        try await reopenedKit.close(reopenedHandle)
        await reopenedStorage.close()
    }
}

#endif
