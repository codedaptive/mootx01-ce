import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SQLite3
import Testing
@testable import CorpusKitTestSupport
@testable import CorpusKit

@Suite(.serialized, .scratchDirectory)
struct BM25OverlayIntegrationTests: IndexStoreRows {
    @Test func a_keyword_write_reloads_nothing() async throws {
        let (storage, store, url) = try await estate()
        defer { Task { await storage.close() } }
        try await store.index(itemID: "new", tokens: ["target", "target"])
        try await store.index(itemID: "a", tokens: ["target", "target", "target"])
        try await joined(store, storage, id: "joined", tokens: ["target"])
        try await store.remove(itemID: "b")
        let (index, mapping) = try await store.buildIndex()
        let terms = ["target", "common", "oldonly"]
        let expected = index.exhaustiveScan(query: BM25Weighting.queryPairs(queryTerms: terms, termMapping: mapping), k: 100)
        #expect(index.exhaustiveScan(query: BM25Weighting.queryPairs(queryTerms: ["target"], termMapping: mapping), k: 100).map(\.itemID) == ["a", "new", "joined"])
        try hideTables(url)
        #expect(try await store.topK(queryTerms: terms, k: 100) == expected)
        #expect(try await store.topK(queryTerms: ["oldonly"], k: 100).isEmpty)
        #expect(!expected.map(\.itemID).contains("b"))
    }

    @Test func a_rolled_back_write_leaves_no_trace() async throws {
        let (storage, store, url) = try await estate()
        defer { Task { await storage.close() } }
        let before = try #require(await store.resident)
        let hits = try await store.topK(queryTerms: ["common", "oldonly"], k: 100)
        await store.beginWrites()
        do {
            try await storage.transaction(isolation: .serializable) { txn in
                _ = try await store.index(itemID: "new", tokens: ["common", "newterm"], into: txn.rowStore)
                _ = try await store.index(itemID: "a", tokens: ["newterm"], into: txn.rowStore)
                throw Rollback.requested
            }
            Issue.record("transaction unexpectedly committed")
        } catch Rollback.requested { }
        await store.abandonWrites()
        let after = try #require(await store.resident)
        #expect(after.documentCount == before.documentCount)
        #expect(after.totalLength == before.totalLength)
        #expect(after.overlayDocumentCount == before.overlayDocumentCount)
        #expect(after.tombstoneCount == before.tombstoneCount)
        #expect(after.documentFrequency(of: "common") == before.documentFrequency(of: "common"))
        #expect(after.documentFrequency(of: "newterm") == before.documentFrequency(of: "newterm"))
        try hideTables(url)
        #expect(try await store.topK(queryTerms: ["common", "oldonly"], k: 100) == hits)
    }

    @Test(arguments: [["common"], ["blue", "green"], ["target", "common"], ["oldonly"], ["missing"]], [1, 3, 10, 100])
    func main_plus_overlay_ranks_like_a_fresh_build(terms: [String], k: Int) async throws {
        let (storage, store, _) = try await estate()
        defer { Task { await storage.close() } }
        try await store.index(itemID: "new", tokens: ["target", "common"])
        try await store.index(itemID: "a", tokens: ["target", "target", "blue"])
        try await joined(store, storage, id: "joined", tokens: ["green", "common"])
        try await joined(store, storage, id: "d", tokens: ["target"])
        try await store.remove(itemID: "b")
        try await store.index(itemID: "c", tokens: [])
        let resident = try #require(await store.resident)
        #expect(resident.overlayDocumentCount > 0)
        let (index, mapping) = try await store.buildIndex()
        let query = BM25Weighting.queryPairs(queryTerms: terms, termMapping: mapping)
        let expected = index.exhaustiveScan(query: query, k: k)
        for algorithm in [InvertedIndex.Algorithm.wand, .blockMaxWand] {
            #expect(try await store.topK(queryTerms: terms, k: k, algorithm: algorithm) == expected)
        }
        let allowed: Set<String> = ["a", "e", "joined"]
        #expect(try await store.topK(queryTerms: terms, k: k, isAllowed: { allowed.contains($0) }) ==
                index.scopedTopK(query: query, k: k, isAllowed: { allowed.contains($0) }))
    }
    @Test(arguments: [("new", false), ("new", true), ("b", true)])
    func shardMergeKeepsResident(secondID: String, drop: Bool) async throws {
        let (storage, store, url) = try await estate()
        defer { Task { await storage.close() } }
        if secondID == "b" {
            try await store.index(itemID: "b", tokens: ["oldonly", "blue"])
        }
        if drop { await store.dropResident(refused: false) }
        let (shard, source, shardURL) = try await estate()
        for id in ["a", secondID, "excluded"] {
            try await source.index(itemID: id, tokens: ["target"])
        }
        await shard.close()
        try await store.mergeShard(url: shardURL, items: [("a", ["target": 1], 1), (secondID, ["target": 1], 1)], using: storage)
        let expected = try await InvertedIndexStore(storage: storage).liveCounts()
        #expect(await store.counts == expected)
        let frequencies = try await termFreqRows(storage)
        let lengths = try await docLenRows(storage)
        #expect(!frequencies.contains { row in row.itemID == "excluded" })
        #expect(!lengths.contains { row in row.itemID == "excluded" })
        let fresh = try await store.buildIndex()
        #expect(fresh.termMapping["oldonly"] == nil)
        if !drop { try hideTables(url) }
        #expect(try await store.topK(queryTerms: ["target"], k: 10).map(\.itemID) == ["a", secondID])
        #expect(try await store.topK(queryTerms: ["oldonly"], k: 10).isEmpty)
    }
}
