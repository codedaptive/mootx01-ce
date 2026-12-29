// Conformance tests for InvertedIndex (WAND / BMW). The BM25Weighting, BM25Index and
// InvertedIndexStore suites are in their own files, named in the coverage list below.
//
// Test vectors from retrieval algorithms reference §2.9 (SPARSE-1..4).
// Every InvertedIndexStore test runs on both an InMemoryStorage and a real
// SQLiteStorage backend.
//
// Suite coverage:
//   - SPARSE-1: arbitrary SPLADE-style weights, WAND, k=2
//   - SPARSE-2: tie-break by doc_id, k=1
//   - SPARSE-3: BM25 weighting reproduces ranking (quantized impact table) (BM25WeightingTests.swift)
//   - SPARSE-4: Block-Max WAND == WAND == full-scan (exact top-k equivalence)
//   - WAND == BMW == exhaustive: all three return identical ordered lists
//   - BM25Index BM25-ranking reproduction: the refactored BM25Index produces
//     the same ordering as the original through-the-engine path (BM25IndexRoutingTests.swift)
//   - InvertedIndexStore round-trip (InMemory and SQLite; InvertedIndexStoreTests.swift): index, persist,
//     reopen, query, and the exact iix_termfreqs / iix_doclens rows after
//     index, re-index, empty re-index, a double index in one transaction and
//     remove; remove and deleteAll each delete in one transaction of their own

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitInMemory
@testable import CorpusKit
import CorpusKitProviders
import CorpusKitTestSupport

// MARK: - InvertedIndex conformance tests (SPARSE-1..4)

@Suite("InvertedIndex — SPARSE conformance vectors", .scratchDirectory)
struct InvertedIndexConformanceTests {

    /// `scopedTopK` ranks the admitted items exactly as the exhaustive scan
    /// would rank them alone: doc2 is the estate-wide best, and a scope that
    /// excludes it returns doc3 then doc4 in exhaustive order. This is the
    /// scope-first read a wing-scoped recall relies on.
    @Test("SPARSE-0 the scoped read ranks only admitted items")
    func scopedTopKRanksOnlyAdmittedItems() {
        let index = buildIndexFromRawPostings([
            0: [("doc1", 300), ("doc2", 100), ("doc4", 200)],
            1: [("doc2", 400), ("doc3", 500), ("doc4", 100)],
            2: [("doc1", 50),  ("doc3", 150)]
        ])
        let query = Self.bm25Query([0, 1])
        let scoped = index.scopedTopK(query: query, k: 2) { $0 == "doc3" || $0 == "doc4" }
        #expect(scoped.map(\.itemID) == ["doc3", "doc4"])
        #expect(abs((scoped.first?.impact ?? 0) - 500.0) < 0.01)
        #expect(abs((scoped.last?.impact ?? 0) - 300.0) < 0.01)
        let all = index.scopedTopK(query: query, k: 4) { _ in true }
        #expect(all.map(\.itemID) == index.exhaustiveScan(query: query, k: 4).map(\.itemID))
        #expect(index.scopedTopK(query: query, k: 2) { _ in false }.isEmpty)
    }

    // SPARSE-1 from retrieval algorithms reference §2.9.
    // Index: termA→[(1,300),(2,100),(4,200)], termB→[(2,400),(3,500),(4,100)], termC→[(1,50),(3,150)]
    // Query: [(termA,qw=100),(termB,qw=100)], k=2
    // Expected top-2 (score DESC, docID ASC):
    //   doc2: (100+400)*100 = 50000
    //   doc3: (500)*100     = 50000   → doc2 < doc3 on tie
    @Test("SPARSE-1 WAND top-2 matches exhaustive scan")
    func sparse1WANDTopK() {
        let index = buildIndexFromRawPostings([
            0: [("doc1", 300), ("doc2", 100), ("doc4", 200)],  // termA
            1: [("doc2", 400), ("doc3", 500), ("doc4", 100)],  // termB
            2: [("doc1", 50),  ("doc3", 150)]                  // termC
        ])
        let query = Self.bm25Query([0, 1])

        let wandHits = index.topK(query: query, k: 2, algorithm: .wand)
        let bmwHits  = index.topK(query: query, k: 2, algorithm: .blockMaxWand)
        let scanHits = index.exhaustiveScan(query: query, k: 2)

        // All three must return (doc2, doc3) with doc2 first (id tie-break).
        for hits in [wandHits, bmwHits, scanHits] {
            #expect(hits.count == 2, "expected 2 results, got \(hits.count)")
            #expect(hits[0].itemID == "doc2", "first result must be doc2, got \(hits[0].itemID)")
            #expect(hits[1].itemID == "doc3", "second result must be doc3, got \(hits[1].itemID)")
            // Score: 50000 / QUANT_SCALE = 500.0
            #expect(abs(hits[0].impact - 500.0) < 0.01,
                    "doc2 score: expected 500.0, got \(hits[0].impact)")
            #expect(abs(hits[1].impact - 500.0) < 0.01,
                    "doc3 score: expected 500.0, got \(hits[1].impact)")
        }

        #expect(wandHits.map(\.itemID) == bmwHits.map(\.itemID),
                "WAND and BMW must produce identical ordered item IDs")
        #expect(wandHits.map(\.itemID) == scanHits.map(\.itemID),
                "WAND and exhaustive scan must produce identical ordered item IDs")
    }

    // SPARSE-2: same index, same query, k=1. Expected: doc2 (tie at 50000, smaller id wins).
    @Test("SPARSE-2 tie-break by doc_id, k=1")
    func sparse2TieBreak() {
        let index = buildIndexFromRawPostings([
            0: [("doc1", 300), ("doc2", 100), ("doc4", 200)],
            1: [("doc2", 400), ("doc3", 500), ("doc4", 100)],
            2: [("doc1", 50),  ("doc3", 150)]
        ])
        let query = Self.bm25Query([0, 1])

        let wandHits = index.topK(query: query, k: 1, algorithm: .wand)
        let bmwHits  = index.topK(query: query, k: 1, algorithm: .blockMaxWand)
        let scanHits = index.exhaustiveScan(query: query, k: 1)

        for hits in [wandHits, bmwHits, scanHits] {
            #expect(hits.count == 1)
            #expect(hits[0].itemID == "doc2",
                    "expected doc2 (smaller id wins 50000 tie), got \(hits[0].itemID)")
        }
    }

    // SPARSE-4: BMW == WAND == exhaustive on a 20-doc corpus. Production blocks
    // hold invertedIndexBlockSize (128) docs, so this corpus fits in one block.
    // The check is that BMW and WAND agree with the exhaustive scan.
    @Test("SPARSE-4 BMW == WAND == exhaustive scan on 20-doc corpus")
    func sparse4BMWEqualsWAND() {
        // Build a corpus with 20 docs and 3 terms with varied impact distributions.
        var rawPostings = [UInt32: [(String, Int32)]]()
        // term0: all 20 docs with decreasing impacts
        rawPostings[0] = (1...20).map { ("doc\($0)", Int32(200 - $0 * 5)) }
        // term1: docs 1..15 with moderate impacts
        rawPostings[1] = (1...15).map { ("doc\($0)", Int32(50 + $0 * 3)) }
        // term2: docs 5..20 with uniform impacts
        rawPostings[2] = (5...20).map { ("doc\($0)", Int32(75)) }

        let index = buildIndexFromRawPostings(rawPostings, numDocs: 20)
        let query: [(termID: UInt32, queryWeight: Int32)] = [
            (termID: 0, queryWeight: 100),
            (termID: 1, queryWeight: 80),
            (termID: 2, queryWeight: 120)
        ]
        let k = 5

        let wandHits = index.topK(query: query, k: k, algorithm: .wand)
        let bmwHits  = index.topK(query: query, k: k, algorithm: .blockMaxWand)
        let scanHits = index.exhaustiveScan(query: query, k: k)

        #expect(wandHits.count == k, "WAND must return k=\(k) hits, got \(wandHits.count)")
        #expect(bmwHits.count  == k, "BMW must return k=\(k) hits, got \(bmwHits.count)")
        #expect(scanHits.count == k, "Exhaustive must return k=\(k) hits, got \(scanHits.count)")

        #expect(wandHits.map(\.itemID) == bmwHits.map(\.itemID),
                "BMW and WAND must produce identical ordered item IDs")
        #expect(wandHits.map(\.itemID) == scanHits.map(\.itemID),
                "WAND and exhaustive scan must produce identical ordered item IDs")

        // Scores must match within float rounding tolerance.
        for i in 0..<k {
            #expect(abs(wandHits[i].impact - scanHits[i].impact) < 0.01,
                    "Score mismatch at rank \(i): WAND=\(wandHits[i].impact) exhaustive=\(scanHits[i].impact)")
        }
    }

    // MARK: — k > N: WAND == BMW == exhaustive when k exceeds corpus size

    // k>N: verify that requesting more results than the corpus contains
    // returns exactly N results (not k), and that all three algorithms agree.
    // This exercises the early-exit path when the priority queue is smaller
    // than k throughout the entire scan.
    @Test("k > corpus size: all algorithms return N results and agree")
    func kLargerThanCorpusSizeReturnsAllDocs() {
        // 3-doc corpus; k = 1000 >> 3.
        let index = buildIndexFromRawPostings([
            0: [("alpha", 300), ("beta", 200), ("gamma", 100)],
            1: [("alpha", 150), ("gamma", 250)]
        ], numDocs: 3)
        let query = Self.bm25Query([0, 1])
        let k = 1000

        let wandHits = index.topK(query: query, k: k, algorithm: .wand)
        let bmwHits  = index.topK(query: query, k: k, algorithm: .blockMaxWand)
        let scanHits = index.exhaustiveScan(query: query, k: k)

        // All three must return exactly 3 docs (corpus size), not 1000.
        #expect(wandHits.count == 3,
                "WAND k=1000 on 3-doc corpus must return 3, got \(wandHits.count)")
        #expect(bmwHits.count  == 3,
                "BMW k=1000 on 3-doc corpus must return 3, got \(bmwHits.count)")
        #expect(scanHits.count == 3,
                "Exhaustive k=1000 on 3-doc corpus must return 3, got \(scanHits.count)")

        #expect(wandHits.map(\.itemID) == bmwHits.map(\.itemID),
                "WAND and BMW must produce identical ordered item IDs for k>N")
        #expect(wandHits.map(\.itemID) == scanHits.map(\.itemID),
                "WAND and exhaustive must produce identical ordered item IDs for k>N")

        // Scores must match within float rounding tolerance.
        for i in 0..<3 {
            #expect(abs(wandHits[i].impact - scanHits[i].impact) < 0.01,
                    "Score mismatch at rank \(i) for k>N: WAND=\(wandHits[i].impact) exhaustive=\(scanHits[i].impact)")
        }
    }
    @Test(arguments: ["wand", "blockMaxWand", "exhaustiveScan", "scopedTopK"])
    func rankingDropsZeroImpact(path: String) {
        let index = buildIndexFromRawPostings([
            0: [("a-zero", 0), ("b-high", 300), ("c-low", 100)]
        ], numDocs: 3)
        let query = Self.bm25Query([0])
        let hits: [SparseHit]
        switch path {
        case "wand":
            hits = index.topK(query: query, k: 10, algorithm: .wand)
        case "blockMaxWand":
            hits = index.topK(query: query, k: 10, algorithm: .blockMaxWand)
        case "exhaustiveScan":
            hits = index.exhaustiveScan(query: query, k: 10)
        default:
            hits = index.scopedTopK(query: query, k: 10) { _ in true }
        }
        #expect(hits.map(\.itemID) == ["b-high", "c-low"])
    }

    @Test("Empty query returns empty results")
    func emptyQueryEmpty() {
        let index = buildIndexFromRawPostings([
            0: [("doc1", 100), ("doc2", 200)]
        ])
        let wandHits = index.topK(query: [], k: 5, algorithm: .wand)
        let bmwHits  = index.topK(query: [], k: 5, algorithm: .blockMaxWand)
        let scanHits = index.exhaustiveScan(query: [], k: 5)
        #expect(wandHits.isEmpty)
        #expect(bmwHits.isEmpty)
        #expect(scanHits.isEmpty)
    }

    @Test("k=0 returns empty results")
    func kZeroEmpty() {
        let index = buildIndexFromRawPostings([
            0: [("doc1", 100)]
        ])
        let hits = index.topK(query: Self.bm25Query([0]), k: 0, algorithm: .wand)
        #expect(hits.isEmpty)
    }

    @Test("Query term not in index returns empty")
    func unknownTermEmpty() {
        let index = buildIndexFromRawPostings([
            0: [("doc1", 100)]
        ])
        let hits = index.topK(query: Self.bm25Query([99]), k: 5, algorithm: .wand)
        #expect(hits.isEmpty)
    }

    @Test("Single doc returns that doc")
    func singleDocResult() {
        let index = buildIndexFromRawPostings([
            0: [("item-x", 250)]
        ])
        let hits = index.topK(query: Self.bm25Query([0]), k: 5, algorithm: .blockMaxWand)
        #expect(hits.count == 1)
        #expect(hits[0].itemID == "item-x")
        // Score = 100 * 250 / 100 = 250.0
        #expect(abs(hits[0].impact - 250.0) < 0.01)
    }

    @Test("ID tie-break: smaller item_id wins at equal score")
    func tieBreakSmallerId() {
        // Two docs with identical scores.
        let index = buildIndexFromRawPostings([
            0: [("apple", 100), ("zebra", 100)]
        ])
        let hits = index.topK(query: Self.bm25Query([0]), k: 1, algorithm: .blockMaxWand)
        #expect(hits.count == 1)
        #expect(hits[0].itemID == "apple", "smaller id 'apple' must win over 'zebra'")
    }
}
