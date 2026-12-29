// VectorStoreTests+ColumnProjection.swift
//
// VectorStoreTests: findByKeyword and recentItemIDs after the column projection, and an empty keyword
// query. The suite: VectorStoreTests.swift; its helpers: VectorStoreTests+Fixtures.swift.

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
import IntellectusLib
@testable import SynapseKit

extension VectorStoreTests {
    /// `findByKeyword` does not read payload blobs.
    ///
    /// `findByKeyword` projects `item_id` only, so payload blobs are never read.
    /// This test checks that item-ID results still come back when the projected
    /// row has no `payload` key, so the path does not depend on the payload.
    @Test func findByKeywordResultsCorrectAfterColumnProjection() async throws {
        let store = try await makeStore()
        let t0 = Date(timeIntervalSince1970: 1_700_000_000)
        // Insert items with recognizable IDs; the payload is large-ish
        // to make any accidental blob read noticeable in profiling.
        for item in ["proj-alpha", "proj-bravo", "proj-charlie"] {
            for model in ["model-a", "model-b"] {
                try await store.addVector(
                    itemID: item,
                    engram: Engram(blocks: 0xAAAA_BBBB_CCCC_DDDD,
                                   0xEEEE_FFFF_0000_1111,
                                   0x2222_3333_4444_5555,
                                   0x6666_7777_8888_9999),
                    modelID: model,
                    modelVersion: "1.0",
                    filedAt: t0)
            }
        }
        // Limit 3 must return all three projected items, confirming that
        // the distinct-item counting logic works with projected rows that
        // carry only item_id (no payload key present).
        let hits = try await store.findByKeyword("proj", limit: 3)
        #expect(hits.count == 3)
        #expect(Set(hits) == Set(["proj-alpha", "proj-bravo", "proj-charlie"]))
    }

    /// `recentItemIDs` returns correct results with column projection.
    ///
    /// `recentItemIDs` projects `item_id` and `filed_at` only; the projection must
    /// not break the distinct-item dedup or the newest-first ordering.
    @Test func recentItemIDsCorrectAfterColumnProjection() async throws {
        let store = try await makeStore()
        let t0 = Date(timeIntervalSince1970: 1_700_000_000)
        // Three items at distinct filing times; two models each (to
        // exercise the multi-row-per-item path with projected rows).
        let items: [(String, TimeInterval)] = [
            ("oldest", 0.0), ("middle", 100.0), ("newest", 200.0)
        ]
        for (item, offset) in items {
            for model in ["model-x", "model-y"] {
                try await store.addVector(
                    itemID: item,
                    engram: Engram(blocks: 7, 7, 7, 7),
                    modelID: model,
                    modelVersion: "1.0",
                    filedAt: t0.addingTimeInterval(offset))
            }
        }
        // Newest-first ordering must hold with projection active.
        let top2 = try await store.recentItemIDs(limit: 2)
        #expect(top2 == ["newest", "middle"],
            "projection must not break newest-first ordering")
        let all3 = try await store.recentItemIDs(limit: 10)
        #expect(all3 == ["newest", "middle", "oldest"],
            "projection must not break full enumeration")
    }

    /// Empty query returns empty immediately — guard against LIKE '%%' full-scan.
    ///
    /// Regression guard for the fail-safe: an empty
    /// query string must short-circuit before issuing any SQL, not match every
    /// row in the table via LIKE '%%'.
    @Test func findByKeywordEmptyQueryReturnsEmpty() async throws {
        let store = try await makeStore()
        // Insert a vector so the table is non-empty; an unguarded empty query
        // would match it via LIKE '%%'.
        try await store.addVector(
            itemID: "some-item",
            engram: Engram(blocks: 1, 2, 3, 4),
            modelID: "test-model",
            modelVersion: "1.0",
            filedAt: Date())
        let result = try await store.findByKeyword("", limit: 100)
        #expect(result.isEmpty, "empty query must return empty without scanning")
    }
}
