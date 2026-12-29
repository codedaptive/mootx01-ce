// VectorStoreTests+FindNearestOrder.swift
//
// VectorStoreTests: findNearest bounds its count by the limit, sorts by distance and breaks ties by
// vector hash. The suite: VectorStoreTests.swift; its helpers: VectorStoreTests+Fixtures.swift.

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
import IntellectusLib
@testable import SynapseKit

extension VectorStoreTests {
    /// `findNearest` returns exactly `limit` results when the corpus is
    /// larger than `limit`. Inserts 100 vectors and requests 5 — the
    /// result count must be exactly 5.
    @Test func findNearestReturnsBoundedCountEqualToLimit() async throws {
        let store = try await makeStore()
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        for i in 1...100 {
            try await store.addVector(
                itemID: "drawer-\(String(format: "%03d", i))",
                engram: Engram(blocks: UInt64(i), 0, 0, 0),
                modelID: "minilm",
                modelVersion: "1.0.0",
                filedAt: now
            )
        }
        let probe = Engram(blocks: 0, 0, 0, 0)
        let result = try await store.findNearest(probe: probe,
                                                 modelID: "minilm",
                                                 limit: 5)
        #expect(result.count == 5)
    }

    /// `findNearest` results are sorted by Hamming distance ascending.
    @Test func findNearestResultsAreSortedByDistanceAscending() async throws {
        let store = try await makeStore()
        try await seedCorpus(store)
        let probe = Engram(blocks: 0, 0, 0, 0)
        let matches = try await store.findNearest(probe: probe,
                                                  modelID: "minilm",
                                                  limit: 4)
        for i in 1..<matches.count {
            #expect(matches[i - 1].distance <= matches[i].distance)
        }
    }

    /// When two candidates have identical Hamming distance from the probe,
    /// `findNearest` breaks the tie by vecHash — the FNV-1a content hash of
    /// the payload bytes (SPEC B-6) — so the order is identical across
    /// estate provisionings regardless of which item drew which UUID.
    /// itemID remains the FINAL backstop for byte-identical payloads.
    @Test func findNearestTieBreakByVecHashIsStable() async throws {
        let store = try await makeStore()
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let eA = Engram(blocks: 1, 0, 0, 0)   // popcount 1
        let eB = Engram(blocks: 2, 0, 0, 0)   // popcount 1 — tied distance
        // Deliberately file so that the itemID order OPPOSES the vecHash
        // order for one of the two possible hash outcomes — the assertion
        // below derives the expected winner from the hashes alone.
        try await store.addVector(itemID: "zzz-drawer",
                                  engram: eA,
                                  modelID: "minilm",
                                  modelVersion: "1.0.0",
                                  filedAt: now)
        try await store.addVector(itemID: "aaa-drawer",
                                  engram: eB,
                                  modelID: "minilm",
                                  modelVersion: "1.0.0",
                                  filedAt: now)
        let probe = Engram(blocks: 0, 0, 0, 0)
        let matches = try await store.findNearest(probe: probe,
                                                  modelID: "minilm",
                                                  limit: 2)
        #expect(matches.count == 2)
        let first = fnv1a64(eA.wireBytes) < fnv1a64(eB.wireBytes)
            ? "zzz-drawer" : "aaa-drawer"
        #expect(matches[0].itemID == first)
        #expect(matches[1].itemID == (first == "zzz-drawer" ? "aaa-drawer" : "zzz-drawer"))
    }
}
