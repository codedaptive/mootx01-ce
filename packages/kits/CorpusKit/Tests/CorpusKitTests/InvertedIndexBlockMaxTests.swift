// InvertedIndexBlockMaxTests.swift
//
// Block-Max WAND must return the exhaustive top-k — ids AND integer scores —
// on a corpus whose posting lists span several blocks. A block skip that
// carries a list past a live candidate makes that candidate score without the
// list's contribution (a partial score) or drop out entirely; on the ConvoMem
// wing that put the BM25 #2 document at rank 34 and dropped the #1 document.
// The corpus, seed and expectations are shared with the Rust port's test.
//
// The Zipf suite (InvertedIndexZipfTests.swift) checks the logarithmic cursor (binary-searched block
// lookup, forward block index, galloping seek) on lists spanning up to 157
// blocks: BMW, WAND and the exhaustive scan agree on every query, the cursor
// agrees with a linear reference at every target, and a 40-term query's block
// comparisons stay within the logarithmic bound (counted, not timed). The
// generator is integer-only; the Rust port uses the same seed and arithmetic, so both
// ports build the same index and pin the same top-k fingerprint.

import Foundation
import Testing
@testable import CorpusKit

@Suite("InvertedIndex Block-Max WAND block skip")
struct InvertedIndexBlockMaxTests {
    @Test func topKAtIntMaxReturnsEveryHit() {
        let index = InvertedIndex(postings: [
            0: [
                ImpactPosting(itemID: "a", impact: 20),
                ImpactPosting(itemID: "b", impact: 30),
                ImpactPosting(itemID: "c", impact: 10),
            ],
            1: [ImpactPosting(itemID: "d", impact: 40)],
        ], numDocs: 4)
        let query: [(termID: UInt32, queryWeight: Int32)] = [(0, invertedIndexQuantScale)]
        #expect(index.topK(query: query, k: Int.max, algorithm: .wand).map(\.itemID) == ["b", "a", "c"])
        #expect(index.topK(query: query, k: Int.max, algorithm: .blockMaxWand).map(\.itemID) == ["b", "a", "c"])
    }

    /// Failure mode: a block skip strands a list past a live candidate, so BMW
    /// reports d0690/d0400 with partial scores (or misses one) while WAND and
    /// the exhaustive scan agree.
    @Test("BMW equals the exhaustive oracle on ids and scores across block skips")
    func bmwBlockSkipKeepsEveryContribution() {
        let (index, query) = Self.blockSkipCorpus()
        let k = 10
        func key(_ hits: [SparseHit]) -> [String] {
            hits.map { "\($0.itemID):\(Int64(($0.impact * Float(invertedIndexQuantScale)).rounded()))" }
        }
        let scan = key(index.exhaustiveScan(query: query, k: k))
        #expect(key(index.topK(query: query, k: k, algorithm: .wand)) == scan)
        #expect(key(index.topK(query: query, k: k, algorithm: .blockMaxWand)) == scan)
    }
}
