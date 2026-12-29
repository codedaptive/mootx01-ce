// EstateCloseMapCensusTests.swift
// T3: close() empties every per-estate map. Design notes are in
// EstateCloseStorageTests.swift.

import Testing
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

// MARK: - T3: per-estate map census after close

/// T3 — close() empties every per-estate map: the complete map census from
/// GeniusLocusKit.swift is verified against the closed handle.
///
/// Maps censused:
///   registry, mountStates, storages, diaryStores, kgStores,
///   fingerprintStores, matrixTiers, matrixRecordStores,
///   matrixRefreshWorkers, nodeTopologyProviders, corpusKits,
///   vectorStores, grantStores, scopeVaults
/// (The encode queue/drain/HLC now live inside the Corpus — CorpusKit owns the
/// ingest pipeline — and are torn down when corpusKits[handle] is released.)
@Suite("close() — per-estate map census", .scratchDirectory)
struct EstateCloseMapCensusTests {

    @Test
    func closeEmptiesAllPerEstateMapEntries() async throws {
        let kit = GeniusLocusKit()
        let storage = makeInMemoryStorage()

        // Provision a GLK estate so corpus, vectorStore, and encodeQueue are all wired.
        let params = EstateProvisionParams(
            estateName: "MapCensusTest",
            kind: .glk,
            zoomWindowLow: 0,
            zoomWindowHigh: 5,
            frameworkProfile: "MapCensusProfile",
            syncMode: .none,
            lifetime: .ephemeral
        )
        let handle = try await kit.provision(newDatabase: try await newEstateDatabase(storage), storage: storage, owner: closeStorageTestOwner, params: params, now: fixedReferenceTime)

        // Sanity: before close, core maps are populated.
        let regBefore = await kit.registry[handle]
        #expect(regBefore != nil, "registry must be populated before close")
        // There is no auditLogs dictionary; audit reads go through storage directly.
        let mountBefore = await kit.mountStates[handle]
        #expect(mountBefore == .mounted, "mountStates must be .mounted before close")
        let storBefore = await kit.storages[handle]
        #expect(storBefore != nil, "storages must be populated before close")
        let corpusBefore = await kit.corpusKits[handle]
        #expect(corpusBefore != nil, "corpusKits must be wired (GLK kind) before close")
        let vsBefore = await kit.vectorStores[handle]
        #expect(vsBefore != nil, "vectorStores must be wired (GLK kind) before close")

        try await kit.close(handle)

        // After close, all per-estate map entries must be nil / absent.

        // Core registry maps
        let regAfter = await kit.registry[handle]
        #expect(regAfter == nil, "registry[handle] must be nil after close")

        // There is no auditLogs dictionary, so no per-estate map to check.

        let mountAfter = await kit.mountStates[handle]
        #expect(mountAfter == nil, "mountStates[handle] must be nil after close")

        // Storage — the leak fix
        let storAfter = await kit.storages[handle]
        #expect(storAfter == nil, "storages[handle] must be nil after close (leak fix #28)")

        // Sub-store registrations
        let corpusAfter = await kit.corpusKits[handle]
        #expect(corpusAfter == nil, "corpusKits[handle] must be nil after close")

        let vsAfter = await kit.vectorStores[handle]
        #expect(vsAfter == nil, "vectorStores[handle] must be nil after close")

        // Lazy-built stores (not wired for this test — assert absence, not value)
        let diaryAfter = await kit.diaryStores[handle]
        #expect(diaryAfter == nil, "diaryStores[handle] must be nil after close")

        let kgAfter = await kit.kgStores[handle]
        #expect(kgAfter == nil, "kgStores[handle] must be nil after close")

        let fpAfter = await kit.fingerprintStores[handle]
        #expect(fpAfter == nil, "fingerprintStores[handle] must be nil after close")

        let matrixAfter = await kit.matrixTiers[handle]
        #expect(matrixAfter == nil, "matrixTiers[handle] must be nil after close")

        let calRegAfter = await kit.matrixRecordStores[handle]
        #expect(calRegAfter == nil, "matrixRecordStores[handle] must be nil after close")

        let matPersAfter = await kit.matrixRefreshWorkers[handle]
        #expect(matPersAfter == nil, "matrixRefreshWorkers[handle] must be nil after close")

        let nodeTopoAfter = await kit.nodeTopologyProviders[handle]
        #expect(nodeTopoAfter == nil, "nodeTopologyProviders[handle] must be nil after close")

        // The encode QUEUE + DRAIN worker now live inside the Corpus (CorpusKit
        // owns the ingest pipeline). close() calls corpusKits[handle]?
        // .dropIngestQueue() then releases corpusKits[handle], so the
        // corpusKits-nil assertion above covers teardown of the encode pipeline;
        // GLK holds no per-handle encodeQueues/encodeHLCs/encodeDrainWorkers maps.

        // Grant surface maps (dropped by dropGrantSurface)
        let grantStoreAfter = await kit.grantStores[handle]
        #expect(grantStoreAfter == nil, "grantStores[handle] must be nil after close")

        let scopeVaultAfter = await kit.scopeVaults[handle]
        #expect(scopeVaultAfter == nil, "scopeVaults[handle] must be nil after close")
    }
}
