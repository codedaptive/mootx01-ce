// VectorStoreTests+FindByKeyword.swift
//
// VectorStoreTests: findByKeyword matching and limits, literal wildcard characters, recent item IDs,
// and the hybrid overlap with findNearest. The suite: VectorStoreTests.swift; its helpers:
// VectorStoreTests+Fixtures.swift.

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
import IntellectusLib
@testable import SynapseKit

extension VectorStoreTests {
    /// `findByKeyword` returns item IDs matching the query.
    @Test func testFindByKeywordReturnsMatchingItems() async throws {
        let store = try await makeStore()
        try await seedCorpus(store)
        let hits = try await store.findByKeyword("alpha", limit: 10)
        #expect(hits == ["alpha-doc"])
    }

    /// `limit` counts DISTINCT item IDs, not table rows. The vectors table
    /// holds many rows per item (one binary row per model slot, plus float
    /// rows), so a row-scoped limit silently shrinks the probe window ~10×
    /// on production ensembles — the contradiction hunter and
    /// VectorSimilaritySignal both size their sweeps in ITEMS. Regression:
    /// three items under two models each (6 rows); limit 3 must return all
    /// three items, not the two items the first three rows dedupe to.
    @Test func testFindByKeywordLimitCountsDistinctItemsNotRows() async throws {
        let store = try await makeStore()
        let t0 = Date(timeIntervalSince1970: 1_700_000_000)
        for item in ["probe-a", "probe-b", "probe-c"] {
            for model in ["model-one", "model-two"] {
                try await store.addVector(
                    itemID: item,
                    engram: Engram(blocks: 1, 2, 3, 4),
                    modelID: model,
                    modelVersion: "1.0",
                    filedAt: t0)
            }
        }
        let hits = try await store.findByKeyword("probe", limit: 3)
        #expect(hits == ["probe-a", "probe-b", "probe-c"],
            "limit must count distinct items — a row-scoped limit returns only the items the first N rows cover")
    }

    /// `_` in the query is a literal underscore, not a one-character wildcard.
    @Test func testFindByKeywordUnderscoreMatchesLiterally() async throws {
        let store = try await makeStore(withItems: ["a_c", "abc"])
        let hits = try await store.findByKeyword("a_c", limit: 10)
        #expect(hits == ["a_c"])
    }

    /// `%` in the query is a literal percent sign, not an any-run wildcard.
    @Test func testFindByKeywordPercentMatchesLiterally() async throws {
        let store = try await makeStore(withItems: ["50%off", "50xoff"])
        let hits = try await store.findByKeyword("50%", limit: 10)
        #expect(hits == ["50%off"])
    }

    /// A backslash in the query is a literal backslash: it neither escapes
    /// the character after it nor drops out of the match.
    @Test func testFindByKeywordBackslashMatchesLiterally() async throws {
        let store = try await makeStore(withItems: [#"a\_c"#, #"a\xc"#, "a_c"])
        let hits = try await store.findByKeyword(#"a\_c"#, limit: 10)
        #expect(hits == [#"a\_c"#])
    }

    /// A query with no wildcard characters still matches as a substring.
    @Test func testFindByKeywordPlainQueryMatchesSubstring() async throws {
        let store = try await makeStore(withItems: ["prefix-needle-suffix", "needle", "other"])
        let hits = try await store.findByKeyword("needle", limit: 10)
        #expect(hits == ["needle", "prefix-needle-suffix"])
    }

    /// `recentItemIDs` returns distinct items newest-first — the probe
    /// surface for bounded sweeps (contradiction hunter,
    /// VectorSimilaritySignal), so a bounded window always contains the
    /// latest captures. Multiple rows per item must not duplicate or
    /// displace items.
    @Test func testRecentItemIDsNewestFirstDistinct() async throws {
        let store = try await makeStore()
        let t0 = Date(timeIntervalSince1970: 1_700_000_000)
        // old-item first, two models; then mid-item; then new-item.
        for (item, offset) in [("old-item", 0.0), ("mid-item", 100.0), ("new-item", 200.0)] {
            for model in ["model-one", "model-two"] {
                try await store.addVector(
                    itemID: item,
                    engram: Engram(blocks: 9, 9, 9, 9),
                    modelID: model,
                    modelVersion: "1.0",
                    filedAt: t0.addingTimeInterval(offset))
            }
        }
        let recent = try await store.recentItemIDs(limit: 2)
        #expect(recent == ["new-item", "mid-item"],
            "recentItemIDs must return distinct items newest-first")
        let all = try await store.recentItemIDs(limit: 10)
        #expect(all == ["new-item", "mid-item", "old-item"])
    }

    /// `findByKeyword` returns the empty array when no row matches —
    /// no thrown error, no nil.
    @Test func testFindByKeywordReturnsEmptyForNoMatch() async throws {
        let store = try await makeStore()
        try await seedCorpus(store)
        let hits = try await store.findByKeyword("zebra", limit: 10)
        #expect(hits.isEmpty)
    }

    /// Hybrid retrieval: an item that is both a Hamming neighbour
    /// AND a keyword hit shows up in both result lists. Sanity-
    /// checks that the two retrieval modes are over the same corpus
    /// and do not partition rows.
    @Test func testHybridFindNearestAndFindByKeywordOverlap() async throws {
        let store = try await makeStore()
        try await seedCorpus(store)
        let probe = Engram(blocks: 0, 0, 0, 0)

        let nearest = try await store.findNearest(probe: probe,
                                             modelID: "minilm",
                                             limit: 4)
        let keyword = try await store.findByKeyword("alpha", limit: 10)

        #expect(nearest.contains { $0.itemID == "alpha-doc" })
        #expect(keyword.contains("alpha-doc"))
    }
}
