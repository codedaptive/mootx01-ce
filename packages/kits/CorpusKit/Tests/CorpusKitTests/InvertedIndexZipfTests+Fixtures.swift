// InvertedIndexZipfTests fixtures: the helpers, fakes and fixtures its test files share.

import Foundation
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

extension InvertedIndexZipfTests {
    /// Deterministic integer generator, shared with the Rust port: a 64-bit LCG
    /// (Knuth MMIX constants), drawing `(state >> 33) % bound`.
    struct ZipfLCG {
        var state: UInt64

        /// Next draw in `0..<bound`.
        mutating func next(_ bound: Int) -> Int {
            state = state &* 6364136223846793005 &+ 1442695040888963407
            return Int((state >> 33) % UInt64(bound))
        }

        /// `count` distinct term ids: one draw in four comes from the 100 most
        /// frequent terms (lists of 300 to 20,000 postings), three in four are
        /// uniform over every term, so a long query carries a handful of long lists
        /// and many short ones.
        mutating func queryTerms(_ count: Int, termCount: Int) -> [UInt32] {
            var terms: [UInt32] = []
            while terms.count < count {
                let term = UInt32(next(4) == 0 ? next(100) : next(termCount))
                if !terms.contains(term) { terms.append(term) }
            }
            return terms
        }
    }

    /// The synthetic Zipf corpus: 20,000 documents, 2,000 terms.
    enum ZipfCorpus {
        static let docCount = 20_000
        static let termCount = 2_000
        static let seed: UInt64 = 0x5EED_B10C_4A11_0001

        /// The index, then the 30 agreement queries drawn from the generator state
        /// the index leaves (query q has 5 + 40q/29 terms: 5 up to 45).
        /// Term t occurs in min(20,000, 30,000 / (t + 1)) documents (terms 0-2 in at
        /// least 10,000, i.e. ≥ 79 blocks), placed at `(j * a + b) % 20,000` for an
        /// `a` coprime to 20,000 so the documents are distinct; impacts in 1...50
        /// (many score ties, so the item-id tie-break is exercised).
        /// Built once, on the serial CPU fixture queue (`runCPUBoundTestWork`).
        static let built: Task<(index: InvertedIndex, queries: [[UInt32]]), Error> = Task.detached {
            try await runCPUBoundTestWork {
                let documentIDs = (0..<docCount).map { docID($0) }
                var rng = ZipfLCG(state: seed)
                var postings: [UInt32: [ImpactPosting]] = [:]
                for t in 0..<termCount {
                    let df = min(docCount, 30_000 / (t + 1))
                    // Odd and not a multiple of 5: coprime to 20,000 = 2^5 * 5^4.
                    var a = rng.next(docCount) | 1
                    while a % 5 == 0 { a += 2 }
                    let b = rng.next(docCount)
                    var list: [ImpactPosting] = []
                    list.reserveCapacity(df)
                    for j in 0..<df {
                        let doc = (j * a + b) % docCount
                        list.append(ImpactPosting(itemID: documentIDs[doc], impact: Int32(1 + rng.next(50))))
                    }
                    postings[UInt32(t)] = list
                }
                let queries = (0..<30).map { q in rng.queryTerms(5 + (q * 40) / 29, termCount: termCount) }
                return (InvertedIndex(postings: postings, numDocs: docCount), queries)
            }
        }

        /// Zero-padded so string order equals numeric order.
        static func docID(_ n: Int) -> String { String(format: "d%05d", n) }

        /// Query of BM25-weighted terms.
        static func query(_ terms: [UInt32]) -> [(termID: UInt32, queryWeight: Int32)] {
            terms.map { ($0, invertedIndexQuantScale) }
        }
    }

    /// `id:score` per hit, the integer score recovered from the float surface.
    func hitKey(_ hits: [SparseHit]) -> [String] {
        hits.map { "\($0.itemID):\(Int64(($0.impact * Float(invertedIndexQuantScale)).rounded()))" }
    }

    /// FNV-1a 64 over every `id:score;` — pins the exact top-k lists across ports.
    func fnv1a(_ lines: [String]) -> UInt64 {
        var h: UInt64 = 0xcbf2_9ce4_8422_2325
        for line in lines {
            for byte in (line + ";").utf8 {
                h ^= UInt64(byte)
                h = h &* 0x0000_0100_0000_01B3
            }
        }
        return h
    }

    /// FNV-1a of every exhaustive top-50 list. The Rust port pins the same value.
    static let pinnedFingerprint: UInt64 = 18_177_740_648_864_737_282
}
