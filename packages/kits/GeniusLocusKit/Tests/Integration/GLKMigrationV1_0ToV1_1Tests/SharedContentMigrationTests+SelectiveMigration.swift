#if GLK_MIGRATION_V1_0_TO_V1_1

import Testing
import Foundation
import PersistenceKitSchemaMigrations
import CorpusKit
import CorpusKitProviders
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitInMemory
import QueueKit
import SynapseKit
import EngramLib
import SubstrateTypes
@testable import GeniusLocusKitSchemaMigrations
import SQLCipher
@testable import GeniusLocusKit

// SharedContentMigrationTests: a legacy estate migrates selectively (protected rows survive
// byte-identically) and verifies.

extension SharedContentMigrationTests {
    @Test func ledgerThreeLegacyEstateReachesCurrentThroughUpgradeEstate() async throws {
        let (kit, handle, storage, _, url) = try await makeLegacyEstate(
            drawerContents: ["Keep this drawer through the corpus upgrade."], seedProtectedVector: false)
        defer { try? FileManager.default.removeItem(at: url) }
        let format = EstateFormatStore(storage: storage)
        try await format.stamp(.v1_0, now: now)
        #expect(try await storage.currentSchemaVersion(for: "CorpusKit") == 3)
        let queueStorage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await PersistenceKitBackend.openSchema(on: queueStorage)
        let queue = QueueKit(backend: PersistenceKitBackend(storage: queueStorage))
        _ = try await GLKMigrationCatalog.upgrade(
            kit: kit, handle: handle, admission: mintSchemaUpgradeAdmission(), queue: queue, now: now)
        #expect(try await format.readIfPresent() == .v1_19)
        #expect(try await storage.currentSchemaVersion(for: "CorpusKit") == 4)
        for (kitID, version) in [
            ("CorpusKitIndexState", 5), ("CorpusKitProviderCoverage", 1), ("CorpusKitProviderConfiguration", 1),
            ("InvertedIndexStore", 1), ("CorpusKitBasis", 5), ("CorpusKitCounts", 4), ("CorpusKitAttached", 17),
        ] {
            #expect(try await storage.currentSchemaVersion(for: kitID) == version, "\(kitID)")
        }
        #expect(try await !storage.tableExists("chunks"))
        try await kit.close(handle)
        await storage.close()
    }

    // MARK: - Happy path

    @Test func legacyEstateMigratesSelectivelyAndVerifies() async throws {
        let contents = [
            "The migration must keep this drawer intact.",
            "A second drawer with distinct content for recall.",
            "Third drawer about physical page reclamation."
        ]
        let (kit, handle, storage, drawerIDs, url) =
            try await makeLegacyEstate(drawerContents: contents)
        defer { try? FileManager.default.removeItem(at: url) }

        let protectedBefore = try await protectedVectorPayload(storage, itemID: drawerIDs[0])
        #expect(protectedBefore != nil)

        let report = try await kit.runSharedContentMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: now)
        #expect(report.state == .reclaimPending)
        #expect(report.legacyChunkCount == 3)
        #expect(report.legacyVectorKeyCount == 3)
        #expect(report.rebuiltContentCount == 3)

        // Copied chunks and metadata tables are gone (declared dropTable retirement);
        // the separate removed-source owner table is retained with its rows cleared.
        await #expect(throws: (any Error).self) {
            _ = try await storage.rowStore.count(table: "chunks", where: nil)
        }
        await #expect(throws: (any Error).self) {
            _ = try await storage.rowStore.count(table: "corpus_metadata", where: nil)
        }

        // No chunk-keyed vector survives; Drawer-keyed rows exist for every
        // drawer; the unrelated lane's row survived BYTE-IDENTICALLY.
        let vectorRows = try await storage.rowStore.query(
            table: "vectors", where: nil, orderBy: [], limit: nil, offset: nil)
        var itemIDs: Set<String> = []
        for row in vectorRows {
            if case let .text(item)? = row["item_id"] { itemIDs.insert(item) }
        }
        for id in drawerIDs { #expect(itemIDs.contains(id)) }
        #expect(try await protectedVectorPayload(storage, itemID: drawerIDs[0])
            == protectedBefore)

        // The rebuilt lane hydrates directly: BM25 hits ARE drawer IDs.
        let estateObj = try await kit.estate(for: handle)
        let engine = try await CorpusContentEngine(
            storage: storage,
            configuration: CorpusContentConfiguration(
                mode: .attached, indexUnit: .wholeContent),
            source: LocusDrawerCorpusContentSource(estate: estateObj))
        let hits = try await engine.bm25TopK(query: "page reclamation", limit: 5)
        #expect(hits.first?.id == drawerIDs[2])

        // Idempotent re-run: same terminal state, nothing re-deleted.
        let rerun = try await kit.runSharedContentMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: now)
        #expect(rerun.state == .reclaimPending)

        // Reclaim completion runs the PHYSICAL reclamation (WAL checkpoint
        // + VACUUM): the retired legacy tables' pages must actually leave
        // the filesystem, and the status surface must report the outcome.
        let statusBefore = try await kit.sharedContentReclaimStatus(handle: handle)
        #expect(statusBefore.state == .reclaimPending)
        let maintenance = try #require(
            try await kit.completeSharedContentReclaim(handle: handle, admission: mintSchemaUpgradeAdmission(), now: now))
        #expect(maintenance.performed)
        #expect(maintenance.backend == "sqlite")
        #expect(maintenance.freelistPagesAfter == 0)
        #expect(maintenance.reclaimedBytes > 0)
        #expect(maintenance.fileSizeBytesAfter + maintenance.walBytesAfter
            < maintenance.fileSizeBytesBefore + maintenance.walBytesBefore)
        #expect(try await kit.sharedContentMigrationState(handle: handle) == .complete)
        let statusAfter = try await kit.sharedContentReclaimStatus(handle: handle)
        #expect(statusAfter.state == .complete)
        #expect(statusAfter.reclaimedBytes == maintenance.reclaimedBytes)

        // Recall still works over the vacuumed file: the reclamation freed
        // pages, never derived state.
        let postHits = try await engine.bm25TopK(query: "page reclamation", limit: 5)
        #expect(postHits.first?.id == drawerIDs[2])
    }
}

#endif
