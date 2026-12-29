// VectorStoreTests+FindNearest.swift
//
// VectorStoreTests: findNearest returns k sorted results, every row when k is larger than the corpus,
// nothing on an empty store, and the right item IDs. The suite: VectorStoreTests.swift; its helpers:
// VectorStoreTests+Fixtures.swift.

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
import IntellectusLib
@testable import SynapseKit

extension VectorStoreTests {
    // MARK: - findNearest / findByKeyword

    /// `findNearest` returns exactly K results, sorted by Hamming
    /// distance ascending. With a zero probe and the seeded corpus,
    /// the K=2 result must be the two engrams with smallest popcount.
    @Test func testFindNearestReturnsKResultsSortedByDistanceAscending() async throws {
        let store = try await makeStore()
        try await seedCorpus(store)
        let probe = Engram(blocks: 0, 0, 0, 0)

        let matches = try await store.findNearest(probe: probe,
                                             modelID: "minilm",
                                             limit: 2)
        #expect(matches.count == 2)
        #expect(matches.map(\.itemID) == ["alpha-doc", "bravo-doc"])
        #expect(matches.map(\.distance) == [1, 2])
        // Verify sort order is preserved across the full result list.
        for i in 1..<matches.count {
            #expect(matches[i - 1].distance <= matches[i].distance)
        }
    }

    /// K > corpus size returns every row exactly once, still sorted
    /// distance ascending. Probes a zero engram against a 4-row corpus
    /// with K=10 — must return 4 matches in popcount-ascending order.
    @Test func testFindNearestWithKLargerThanCorpusReturnsAllRows() async throws {
        let store = try await makeStore()
        try await seedCorpus(store)
        let probe = Engram(blocks: 0, 0, 0, 0)

        let matches = try await store.findNearest(probe: probe,
                                             modelID: "minilm",
                                             limit: 10)
        #expect(matches.count == 4)
        #expect(matches.map(\.itemID) ==
                       ["alpha-doc", "bravo-doc", "charlie-doc", "delta-doc"])
        #expect(matches.map(\.distance) == [1, 2, 3, 4])
    }

    /// Empty store: `findNearest` returns the empty array without
    /// error. Absence is modeled as `[]`, not as a thrown error.
    @Test func testFindNearestOnEmptyStoreReturnsEmpty() async throws {
        let store = try await makeStore()
        let probe = Engram(blocks: 0xFFFF, 0, 0, 0)
        let matches = try await store.findNearest(probe: probe,
                                             modelID: "minilm",
                                             limit: 5)
        #expect(matches.isEmpty)
    }

    /// Each `VectorMatch.itemID` must correspond to the row whose
    /// engram produced the reported `distance`. Re-derive each match's
    /// distance from the stored engram and confirm the result agrees.
    @Test func testFindNearestIndicesMapToCorrectItemIDs() async throws {
        let store = try await makeStore()
        try await seedCorpus(store)
        let probe = Engram(blocks: 0, 0, 0, 0)

        let matches = try await store.findNearest(probe: probe,
                                             modelID: "minilm",
                                             limit: 4)
        #expect(matches.count == 4)
        for m in matches {
            let stored = try await store.getVector(itemID: m.itemID,
                                             modelID: "minilm")
            #expect(stored != nil)
            let computed = EngramLib.distance(probe, stored!)
            #expect(m.distance == computed,
                    "item \(m.itemID): distance mismatch")
            #expect(m.modelID == "minilm")
        }
    }
}
