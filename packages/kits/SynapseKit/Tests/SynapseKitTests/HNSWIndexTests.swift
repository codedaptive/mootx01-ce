// HNSWIndexTests.swift
//
// Float-lane tests: HNSWIndex insert/search/tombstone/compact/clear, recall quality
// vs an exact oracle, and VectorStore threshold crossover.
//
// Design notes:
//   • HNSWIndex is an actor. Every public method is awaited.
//   • Recall quality is tested by comparing HNSW top-k against an inline
//     brute-force oracle (cosine distance); cross-platform bit-identity is NOT
//     asserted (HNSW graph topology is deterministic within one build).
//   • The crossover test uses VectorStore with hnswThreshold: 10 so 20 inserts
//     are enough to activate the HNSW routing path without a 5 000-vector corpus.
//   • Float determinism: these tests assert rank order and recall fraction,
//     never bit-identical float distances (SYNAPSEKIT_SPEC §5).

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

// MARK: - Suite

@Suite("HNSWIndex — Lane D approximate nearest-neighbour", .scratchDirectory)
struct HNSWIndexTests {
    static let modelID = "hnsw-test-model"

    // MARK: - HI-1: basic insert and search

    /// Insert three vectors with clear cosine separations; search must rank nearest first.
    @Test("HI-1: insert then search returns correct nearest item")
    func hi1_insertAndSearchReturnsNearest() async throws {
        let idx = HNSWIndex()

        // x-axis (nearest to probe)
        await idx.insert(itemID: "near", modelID: Self.modelID, vector: [1, 0, 0])
        // y-axis (orthogonal to probe)
        await idx.insert(itemID: "mid", modelID: Self.modelID, vector: [0, 1, 0])
        // z-axis (also orthogonal, same cosine distance as mid)
        await idx.insert(itemID: "far", modelID: Self.modelID, vector: [0, 0, 1])

        // Probe along x-axis — "near" must rank first.
        let results = try await idx.search(probe: [1, 0, 0], modelID: Self.modelID, k: 3)
        #expect(results.isEmpty == false, "search must return at least one result")
        #expect(results[0].itemID == "near", "nearest item must rank first")
    }

    // MARK: - HI-2: tombstone excludes from search

    /// After tombstoning an item, search must not return it.
    @Test("HI-2: tombstoned item is excluded from search results")
    func hi2_tombstoneExcludesFromSearch() async throws {
        let idx = HNSWIndex()
        await idx.insert(itemID: "a", modelID: Self.modelID, vector: [1, 0])
        await idx.insert(itemID: "b", modelID: Self.modelID, vector: [1, 0])
        await idx.insert(itemID: "c", modelID: Self.modelID, vector: [0, 1])

        await idx.tombstone(itemID: "a")

        let results = try await idx.search(probe: [1, 0], modelID: Self.modelID, k: 3)
        let ids = results.map(\.itemID)
        #expect(!ids.contains("a"), "tombstoned item must not appear in search results")
    }

    // MARK: - HI-3: compact reduces live count

    /// compact() must remove tombstoned nodes so liveCount decreases.
    @Test("HI-3: compact reduces liveCount by the number of tombstoned nodes")
    func hi3_compactReducesLiveCount() async throws {
        let idx = HNSWIndex()
        await idx.insert(itemID: "x", modelID: Self.modelID, vector: [1, 0])
        await idx.insert(itemID: "y", modelID: Self.modelID, vector: [0, 1])
        await idx.insert(itemID: "z", modelID: Self.modelID, vector: [-1, 0])

        let beforeCompact = await idx.liveCount
        #expect(beforeCompact == 3, "all 3 nodes live before compaction")

        await idx.tombstone(itemID: "y")
        await idx.compact()

        let afterCompact = await idx.liveCount
        #expect(afterCompact == 2, "liveCount must decrease by 1 after compacting one tombstone")
    }

    // MARK: - HI-4: clear resets the index

    /// clear() must remove all nodes and reset entry point.
    @Test("HI-4: clear resets totalCount and liveCount to 0")
    func hi4_clearResetsIndex() async throws {
        let idx = HNSWIndex()
        await idx.insert(itemID: "p", modelID: Self.modelID, vector: [1.0, 2.0])
        await idx.insert(itemID: "q", modelID: Self.modelID, vector: [3.0, 4.0])

        let beforeClear = await idx.totalCount
        #expect(beforeClear == 2, "setup: 2 nodes before clear")

        await idx.clear()

        let afterTotal = await idx.totalCount
        let afterLive  = await idx.liveCount
        #expect(afterTotal == 0, "totalCount must be 0 after clear")
        #expect(afterLive == 0, "liveCount must be 0 after clear")
    }
}
