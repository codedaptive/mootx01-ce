// FloatBruteForceIndexTests+RankingAndFilter.swift
//
// FloatBruteForceIndex ties, k, the model filter, tombstones and reproducibility.
// The suite: FloatBruteForceIndexTests.swift; fixtures: FloatBruteForceIndexTests+Fixtures.swift.

import Foundation
import Testing
@testable import SynapseKit
import PersistenceKit

extension FloatBruteForceIndexTests {
    // MARK: - Ordering and tie-break

    @Test("tie-break: equal-distance results sorted by itemID ascending")
    func tieBreakByItemIDAscending() async throws {
        let idx = FloatBruteForceIndex()
        // Two vectors equidistant from the probe (on the unit circle).
        // cos(45°) distance from [1,0] to both [1,1]/√2 and... we use
        // identical vectors to force identical distance.
        let v: [Float] = [1.0, 0.0]
        let arr = buildArray(vectors: [
            (key("zzz"), v),
            (key("aaa"), v),
            (key("mmm"), v),
        ])
        await idx.build(from: arr)
        let results = try await idx.search(probe: payload(v), metric: .cosine, k: 3, filter: nil)
        #expect(results.count == 3)
        // All have identical distance; must be sorted alphabetically by itemID.
        #expect(results[0].key.itemID == "aaa")
        #expect(results[1].key.itemID == "mmm")
        #expect(results[2].key.itemID == "zzz")
    }

    @Test("k larger than corpus returns all results")
    func kLargerThanCorpus() async throws {
        let idx = FloatBruteForceIndex()
        let arr = buildArray(vectors: [
            (key("a"), [1.0, 0.0]),
            (key("b"), [0.0, 1.0]),
        ])
        await idx.build(from: arr)
        let results = try await idx.search(probe: payload([1.0, 0.0]), metric: .cosine, k: 100, filter: nil)
        #expect(results.count == 2)
    }

    // MARK: - Filter

    @Test("filter by modelID excludes other models")
    func filterByModelIDExcludesOtherModels() async throws {
        let idx = FloatBruteForceIndex()
        let arr = buildArray(vectors: [
            (key("a", model: "model-a"), [1.0, 0.0]),
            (key("b", model: "model-b"), [1.0, 0.0]),   // same vector, different model
        ])
        await idx.build(from: arr)
        let probe = payload([1.0, 0.0])
        let filter = MetadataFilter(modelID: "model-a")
        let results = try await idx.search(probe: probe, metric: .cosine, k: 5, filter: filter)
        #expect(results.count == 1)
        #expect(results[0].key.itemID == "a")
    }

    @Test("nil filter returns all results")
    func nilFilterReturnsAll() async throws {
        let idx = FloatBruteForceIndex()
        let arr = buildArray(vectors: [
            (key("a", model: "model-a"), [1.0, 0.0]),
            (key("b", model: "model-b"), [1.0, 0.0]),
        ])
        await idx.build(from: arr)
        let results = try await idx.search(probe: payload([1.0, 0.0]), metric: .cosine, k: 5, filter: nil)
        #expect(results.count == 2)
    }

    // MARK: - Tombstone

    @Test("tombstoned slot is excluded from search")
    func tombstonedSlotExcluded() async throws {
        let idx = FloatBruteForceIndex()
        let arr = buildArray(vectors: [
            (key("a"), [1.0, 0.0]),   // slot 0
            (key("b"), [0.0, 1.0]),   // slot 1
        ])
        await idx.build(from: arr)

        // Tombstone slot 0 (itemID "a") — the nearer match for [1,0] under cosine
        try await idx.remove(key: key("a"))

        let results = try await idx.search(probe: payload([1.0, 0.0]), metric: .cosine, k: 2, filter: nil)
        // Only "b" survives
        #expect(results.count == 1)
        #expect(results[0].key.itemID == "b")
    }

    // MARK: - Reproducibility (within-config)

    @Test("cosine search is reproducible across identical calls on same platform")
    func cosineSearchIsReproducible() async throws {
        // Float lane is reproducible within one build/config (SYNAPSEKIT_SPEC §5).
        // This test asserts that two searches with identical input produce identical output.
        // It does NOT assert cross-platform or cross-build bit identity.
        let idx = FloatBruteForceIndex()
        let arr = buildArray(vectors: [
            (key("a"), [0.6, 0.8]),
            (key("b"), [0.0, 1.0]),
            (key("c"), [0.8, 0.6]),
        ])
        await idx.build(from: arr)
        let probe = payload([0.707, 0.707])

        let first  = try await idx.search(probe: probe, metric: .cosine, k: 3, filter: nil)
        let second = try await idx.search(probe: probe, metric: .cosine, k: 3, filter: nil)

        #expect(first.map { $0.key.itemID } == second.map { $0.key.itemID })
        for i in 0..<first.count {
            #expect(first[i].rawDistance == second[i].rawDistance)
        }
    }
}
