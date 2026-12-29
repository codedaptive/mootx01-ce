// ShadowSwapTests+PostSwapCoherence.swift: post-swap coherence.

import Testing
import Foundation
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import SynapseKit

extension ShadowSwapTests {
    // MARK: - Post-swap coherence

    /// After publish + reclaim: only new-generation rows exist; queries return
    /// new-generation results; the HNSW graph's generation matches the new
    /// serving generation; lastServedGraphGeneration is updated.
    @Test("post-swap coherence — only new-gen rows, correct HNSW generation, correct results")
    func postSwapCoherence() async throws {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        // Use a threshold below corpus count so HNSW is built during publish.
        let store = VectorStore(storage: storage, hnswThreshold: 8)

        var rng = makeRNG(seed: 0x5555_6666_7777_8888)
        let oldCorpus = try await populateServing(store: store, modelID: Self.modelID,
                                                   count: Self.corpusCount, rng: &rng)

        // Build initial HNSW graph (generation 0).
        try await store.rebuildHNSWIndex(for: Self.modelID)

        // Begin shadow generation 1.
        let gens = try await store.beginShadowGeneration(modelIDs: [Self.modelID])
        let shadowGen = try #require(gens[Self.modelID])
        #expect(shadowGen == 1, "shadow generation must be 1")

        // Write new corpus under shadow.
        let now = Date(timeIntervalSince1970: 1_700_000_001)
        var newCorpus: [(id: String, v: [Float])] = []
        for i in 0..<Self.corpusCount {
            let v = randomVector(dim: Self.dim, rng: &rng)
            newCorpus.append((id: "new-\(i)", v: v))
            try await store.addPayload(
                itemID: "new-\(i)", vectorIndex: 0,
                payload: VectorPayload(floats: v),
                modelID: Self.modelID, modelVersion: "1",
                filedAt: now
            )
        }

        // Publish: flips serving to generation 1.
        try await store.publishShadowGeneration(modelIDs: [Self.modelID])

        // Reclaim: removes generation-0 rows.
        let summary = try await store.reclaimSupersededGenerations(batchLimit: nil)
        let reclaimedCount = summary[Self.modelID] ?? 0
        #expect(reclaimedCount >= Self.corpusCount,
            "reclaim must remove at least \(Self.corpusCount) old-gen rows; removed \(reclaimedCount)")

        // Coherence check 1: only new-generation items are returned by findNearestFloat.
        let probe = newCorpus[0].v
        let results = try await store.findNearestFloat(
            probe: probe, modelID: Self.modelID, limit: Self.corpusCount)
        #expect(results.isEmpty == false,
            "findNearestFloat must return results after publish + reclaim")
        for match in results {
            #expect(match.itemID.hasPrefix("new-"),
                "all post-swap results must be new-gen items; got '\(match.itemID)'")
            #expect(!match.itemID.hasPrefix("item-"),
                "no old-gen items must appear in results; got '\(match.itemID)'")
        }

        // Coherence check 2: HNSW graph generation matches serving generation.
        // The graph built by publishShadowGeneration is stamped with shadowGen (= 1).
        let servedGraphGen = await store.lastServedGraphGeneration(for: Self.modelID)
        #expect(servedGraphGen == shadowGen,
            "lastServedGraphGeneration must equal new serving generation (\(shadowGen))")

        // Coherence check 3: old corpus items are NOT returned by findNearestFloat.
        // Probe with each old-corpus vector; none should appear in results.
        // (Old rows were deleted by reclaim; the float index was rebuilt from new rows.)
        for item in oldCorpus.prefix(3) {
            let oldProbe = item.v
            let oldResults = try await store.findNearestFloat(
                probe: oldProbe, modelID: Self.modelID, limit: Self.corpusCount)
            for match in oldResults {
                #expect(!match.itemID.hasPrefix("item-"),
                    "old-gen item '\(match.itemID)' must not appear in results after reclaim")
            }
        }

        // Coherence check 4: serving generation is now 1. Confirm by verifying
        // the next beginShadowGeneration allocates generation > shadowGen (= 2).
        // This is the observable proof that serving_generation = shadowGen in the registry.
        let nextGens = try await store.beginShadowGeneration(modelIDs: [Self.modelID])
        let nextShadowGen = try #require(nextGens[Self.modelID])
        #expect(nextShadowGen > shadowGen,
            "next shadow generation (\(nextShadowGen)) must exceed current serving (\(shadowGen)) — proves serving_gen = \(shadowGen) in registry")
    }
}
