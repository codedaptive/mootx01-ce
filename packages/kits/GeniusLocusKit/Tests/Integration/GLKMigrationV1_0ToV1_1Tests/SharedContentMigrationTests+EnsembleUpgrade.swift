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

// SharedContentMigrationTests: adding a provider to a migrated estate covers it and keeps the
// lane dark until then.

extension SharedContentMigrationTests {
    // MARK: - Ensemble upgrade (add a provider to a migrated estate)

    @Test func ensembleUpgradeCoversAddedProviderAndStaysDarkUntilThen() async throws {
        let contents = [
            "Upgrade fixture drawer one about estates.",
            "Upgrade fixture drawer two about coverage."
        ]
        let (kit, handle, storage, drawerIDs, url) =
            try await makeLegacyEstate(drawerContents: contents)
        defer { try? FileManager.default.removeItem(at: url) }

        // Migrate under a ONE-provider configuration and finish reclaim.
        let small: [EmbeddingModel] = [.deterministic]
        let first = try await kit.runSharedContentMigration(
            handle: handle, admission: mintSchemaUpgradeAdmission(), now: now, embeddingModels: small)
        #expect(first.state == .reclaimPending)
        _ = try await kit.completeSharedContentReclaim(handle: handle, admission: mintSchemaUpgradeAdmission(), now: now)
        let smallFP = CorpusContentEngine.configurationFingerprint(
            mode: .attached, models: small)
        #expect(!(await kit.sharedContentLaneMustStayDark(
            storage: storage, admission: mintSchemaUpgradeAdmission(), wiredFingerprint: smallFP)))

        // Wire a LARGER ensemble: the completed record is NOT trusted —
        // the lane goes dark and the estate enters a follow-on upgrade.
        let big: [EmbeddingModel] = [
            .deterministic,
            .randomIndexing(provider: RandomIndexingProvider())
        ]
        let bigFP = CorpusContentEngine.configurationFingerprint(
            mode: .attached, models: big)
        #expect(await kit.sharedContentLaneMustStayDark(
            storage: storage, admission: mintSchemaUpgradeAdmission(), wiredFingerprint: bigFP))

        // The upgrade trains the ADDED provider, backfills ONLY its missing
        // coverage, re-verifies, and restamps the fingerprint.
        let upgraded = try await kit.runSharedContentMigration(
            handle: handle, admission: mintSchemaUpgradeAdmission(), now: now, embeddingModels: big)
        #expect(upgraded.state == .reclaimPending)
        _ = try await kit.completeSharedContentReclaim(handle: handle, admission: mintSchemaUpgradeAdmission(), now: now)
        #expect(!(await kit.sharedContentLaneMustStayDark(
            storage: storage, admission: mintSchemaUpgradeAdmission(), wiredFingerprint: bigFP)))

        // Every provider covers every drawer, and BM25 still serves.
        let estateObj = try await kit.estate(for: handle)
        let engine = try await CorpusContentEngine(
            storage: storage,
            configuration: CorpusContentConfiguration(
                mode: .attached, indexUnit: .wholeContent),
            source: LocusDrawerCorpusContentSource(estate: estateObj),
            models: big)
        #expect(try await engine.coveredCount(modelID: "corpus-deterministic-v1")
            == drawerIDs.count)
        #expect(try await engine.coveredCount(modelID: "random-indexing-v1")
            == drawerIDs.count)
        let hits = try await engine.bm25TopK(query: "coverage", limit: 5)
        #expect(hits.first?.id == drawerIDs[1])
    }
}

#endif
