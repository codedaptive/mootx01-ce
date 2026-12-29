// ShadowSwapTests+Build.swift: no serving gap during a build, and a crash mid-build.

import Testing
import Foundation
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import SynapseKit

extension ShadowSwapTests {
    // MARK: - No serving gap during shadow build

    /// While a shadow is in flight, serving queries return old-generation results.
    /// Old-generation rows remain accessible; shadow rows are invisible to queries.
    @Test("serving queries remain available during shadow build")
    func noServingGap() async throws {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let store = VectorStore(storage: storage)

        var rng = makeRNG(seed: 0x1111_2222_3333_4444)
        let oldCorpus = try await populateServing(store: store, modelID: Self.modelID,
                                                  count: Self.corpusCount, rng: &rng)

        // Begin shadow: allocates generation 1.
        let shadowGens = try await store.beginShadowGeneration(modelIDs: [Self.modelID])
        let shadowGen = try #require(shadowGens[Self.modelID], "beginShadowGeneration must return a generation for modelID")
        #expect(shadowGen == 1,
            "first shadow generation must be 1 (serving starts at 0)")

        // Write shadow vectors (new item set).
        let now = Date(timeIntervalSince1970: 1_700_000_001)
        for i in 0..<Self.corpusCount {
            let v = randomVector(dim: Self.dim, rng: &rng)
            try await store.addPayload(
                itemID: "new-\(i)", vectorIndex: 0,
                payload: VectorPayload(floats: v),
                modelID: Self.modelID, modelVersion: "1",
                filedAt: now
            )
        }

        // Serving query DURING build must return old-generation results.
        let probe = oldCorpus[0].v
        let results = try await store.findNearestFloat(probe: probe,
                                                       modelID: Self.modelID, limit: 5)
        #expect(results.isEmpty == false,
            "serving queries must return results while shadow is in flight")

        // All returned items must be old-generation (no 'new-' prefix).
        for match in results {
            #expect(!match.itemID.hasPrefix("new-"),
                "serving queries must NOT return shadow rows — got '\(match.itemID)'")
        }

        // Nearest to the first old item must be that item itself.
        #expect(results.first?.itemID == oldCorpus[0].id,
            "nearest to item-0's vector must be item-0 during shadow build")
    }

    // MARK: - Crash mid-build → restart allocates a new shadow

    /// If a shadow build is abandoned (crash), reopening the store and calling
    /// beginShadowGeneration allocates a new shadow generation strictly above
    /// the abandoned one. The abandoned rows become reclaimable.
    @Test("crash mid-build — reopen allocates a new shadow beyond the abandoned one")
    func crashMidBuild() async throws {
        let url = scratchURL("gate2", "sqlite3")

        var rng = makeRNG(seed: 0x2222_3333_4444_5555)

        // ── Instance A: begin shadow, write some rows, "crash" ──────────
        let storageA = try await openStorage(at: url)
        let storeA = VectorStore(storage: storageA)
        try await populateServing(store: storeA, modelID: Self.modelID,
                                   count: Self.corpusCount, rng: &rng)

        let gens = try await storeA.beginShadowGeneration(modelIDs: [Self.modelID])
        let abandonedGen = try #require(gens[Self.modelID])
        #expect(abandonedGen == 1, "abandoned shadow must be generation 1")

        // Write one shadow row before "crash" (storage close without publish).
        let now = Date(timeIntervalSince1970: 1_700_000_001)
        try await storeA.addPayload(
            itemID: "shadow-item-0", vectorIndex: 0,
            payload: VectorPayload(floats: randomVector(dim: Self.dim, rng: &rng)),
            modelID: Self.modelID, modelVersion: "1",
            filedAt: now
        )
        await storageA.close()

        // ── Instance B: reopen after "crash" — resume ──────────────────
        let storageB = try await openStorage(at: url)
        let storeB = VectorStore(storage: storageB)

        // Serving generation is still 0 (publish never ran).
        // beginShadowGeneration must allocate generation 2 (> abandoned 1).
        let gens2 = try await storeB.beginShadowGeneration(modelIDs: [Self.modelID])
        let newShadowGen = try #require(gens2[Self.modelID])
        #expect(newShadowGen > abandonedGen,
            "restarted shadow generation (\(newShadowGen)) must exceed the abandoned one (\(abandonedGen))")

        // Serving query is still answered from generation 0 rows.
        // (Build new shadow, do NOT publish yet.)
        var rng2 = makeRNG(seed: 0xAAAA_BBBB_CCCC_DDDD)
        for i in 0..<Self.corpusCount {
            let v = randomVector(dim: Self.dim, rng: &rng2)
            try await storeB.addPayload(
                itemID: "replacement-\(i)", vectorIndex: 0,
                payload: VectorPayload(floats: v),
                modelID: Self.modelID, modelVersion: "1",
                filedAt: now
            )
        }

        // Now publish the new shadow. Serving becomes generation newShadowGen.
        try await storeB.publishShadowGeneration(modelIDs: [Self.modelID])

        // After reclaim, abandoned rows (gen 1) must be gone; only serving rows remain.
        let reclaimSummary = try await storeB.reclaimSupersededGenerations(batchLimit: nil)
        let reclaimedCount = reclaimSummary[Self.modelID] ?? 0
        // Exactly 1 shadow-item row was written in the abandoned session.
        #expect(reclaimedCount >= 1,
            "reclaim must delete at least the 1 abandoned shadow row")

        await storageB.close()
    }
}
