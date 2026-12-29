// ShadowSwapTests+RecallAndPeak.swift: recall of an unswapped model, and the storage peak.

import Testing
import Foundation
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import SynapseKit

extension ShadowSwapTests {
    // MARK: - Recall unchanged (items not in swap batch remain correct)

    /// Items under `altModelID` (not in the swap batch) are unaffected by the
    /// swap: they continue to answer queries correctly throughout the swap lifecycle.
    @Test("Recall unchanged: non-swapped model answers queries correctly throughout swap")
    func recallUnchanged_nonSwappedModel() async throws {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let store = VectorStore(storage: storage)

        var rng = makeRNG(seed: 0x6666_7777_8888_9999)

        // Populate both models with distinct corpora.
        let swapCorpus = try await populateServing(store: store, modelID: Self.modelID,
                                                    count: Self.corpusCount, rng: &rng,
                                                    prefix: "swap")
        let altCorpus  = try await populateServing(store: store, modelID: Self.altModelID,
                                                    count: Self.corpusCount, rng: &rng,
                                                    prefix: "alt")

        // Verify alt model before swap.
        let probe = altCorpus[0].v
        let before = try await store.findNearestFloat(probe: probe,
                                                       modelID: Self.altModelID, limit: 3)
        #expect(before.first?.itemID == "alt-0",
            "Recall unchanged: nearest to alt-0 must be alt-0 before swap")

        // Run the full swap on modelID only — altModelID is not in the batch.
        try await store.beginShadowGeneration(modelIDs: [Self.modelID])
        let now = Date(timeIntervalSince1970: 1_700_000_001)
        for i in 0..<Self.corpusCount {
            let v = randomVector(dim: Self.dim, rng: &rng)
            try await store.addPayload(
                itemID: "new-swap-\(i)", vectorIndex: 0,
                payload: VectorPayload(floats: v),
                modelID: Self.modelID, modelVersion: "1",
                filedAt: now
            )
        }
        try await store.publishShadowGeneration(modelIDs: [Self.modelID])
        try await store.reclaimSupersededGenerations(batchLimit: nil)

        // Alt model query after swap must still return correct results.
        let after = try await store.findNearestFloat(probe: probe,
                                                      modelID: Self.altModelID, limit: 3)
        #expect(after.first?.itemID == "alt-0",
            "Recall unchanged: nearest to alt-0 must still be alt-0 after swap of a different model")
        #expect(!after.isEmpty, "Recall unchanged: alt model must still return results after swap")

        // Swap model must return new results (smoke check).
        let swapProbe = swapCorpus[0].v
        let swapAfter = try await store.findNearestFloat(probe: swapProbe,
                                                          modelID: Self.modelID, limit: 3)
        // Old swap items (prefix "swap-") should be gone; new items have prefix "new-swap-".
        for match in swapAfter {
            #expect(match.itemID.hasPrefix("new-swap-"),
                "Recall unchanged: swap model must return new-gen items after swap; got '\(match.itemID)'")
        }
    }

    // MARK: - Storage peak

    /// peakShadowStorageBytes tracks the cumulative payload bytes written to the
    /// shadow generation. The value is > 0 after adding shadow rows and is
    /// proportional to the number of rows written.
    @Test("Storage peak: peakShadowStorageBytes tracks bytes written to shadow")
    func storagePeak_bytesTracked() async throws {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let store = VectorStore(storage: storage)

        var rng = makeRNG(seed: 0x7777_8888_9999_AAAA)
        try await populateServing(store: store, modelID: Self.modelID,
                                   count: Self.corpusCount, rng: &rng)

        // Peak bytes before shadow starts must be 0.
        let beforeBytes = await store.peakShadowStorageBytes(for: Self.modelID)
        #expect(beforeBytes == 0,
            "Storage peak: peakShadowStorageBytes must be 0 before shadow begins")

        try await store.beginShadowGeneration(modelIDs: [Self.modelID])

        // After beginShadow but before any writes: still 0.
        let afterBeginBytes = await store.peakShadowStorageBytes(for: Self.modelID)
        #expect(afterBeginBytes == 0,
            "Storage peak: peakShadowStorageBytes must be 0 after beginShadow but before writes")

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

        let afterWriteBytes = await store.peakShadowStorageBytes(for: Self.modelID)
        #expect(afterWriteBytes > 0,
            "Storage peak: peakShadowStorageBytes must be > 0 after writing shadow rows")

        // Each float payload is dim * 4 bytes. With corpusCount rows, the peak
        // must be at least corpusCount * dim * 4.
        let minExpected = Int64(Self.corpusCount * Self.dim * 4)
        #expect(afterWriteBytes >= minExpected,
            "Storage peak: peakShadowStorageBytes (\(afterWriteBytes)) must be >= \(minExpected)")
    }
}
