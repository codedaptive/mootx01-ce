// Past 150 lines: the logarithmic cursor checked against its references (the Zipf query table and fingerprint, ordinal order, seek against the linear walk, the comparison bound); five tests of one cursor.

import Foundation
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

@Suite("InvertedIndex logarithmic cursor on a Zipf corpus")
struct InvertedIndexZipfTests {

    /// Failure mode: a block lookup or seek that lands one block or posting off
    /// changes a bound or skips a candidate, so BMW or WAND departs from the
    /// exhaustive oracle (ids, scores or tie order). One case per query; the 30
    /// cases' scans run one job at a time on the serial CPU fixture queue.
    @Test("BMW, WAND and exhaustive agree on queries of 5 to 45 terms, k 10 and 50",
          arguments: 0..<30)
    func zipfQueryAgrees(q: Int) async throws {
        let built = try await ZipfCorpus.built.value
        let index = built.index
        let query = ZipfCorpus.query(built.queries[q])
        for k in [10, 50] {
            let (scan, wand, bmw) = try await runCPUBoundTestWork {
                (hitKey(index.exhaustiveScan(query: query, k: k)),
                 hitKey(index.topK(query: query, k: k, algorithm: .wand)),
                 hitKey(index.topK(query: query, k: k, algorithm: .blockMaxWand)))
            }
            #expect(scan.count == k)
            #expect(wand == scan, "WAND q\(q) k\(k)")
            #expect(bmw == scan, "BMW q\(q) k\(k)")
        }
    }

    /// Failure mode: the two ports draw a different corpus or queries, or rank
    /// them differently, and the shared fingerprint moves.
    @Test("the exhaustive top-50 of the 30 queries carries the cross-port fingerprint")
    func zipfFingerprintPinned() async throws {
        let built = try await ZipfCorpus.built.value
        let index = built.index
        let lists = try await runCPUBoundTestWork {
            built.queries.flatMap {
                hitKey(index.exhaustiveScan(query: ZipfCorpus.query($0), k: 50))
            }
        }
        #expect(fnv1a(lists) == Self.pinnedFingerprint, "fingerprint \(fnv1a(lists))")
    }

    /// Failure mode: the build numbers items out of item_id order, so a
    /// traversal, pivot or tie-break on ordinals disagrees with one on the ids.
    @Test("item ordinals follow item_id string order on a shuffled set")
    func ordinalsFollowStringOrder() {
        // Mixed lengths, prefixes, digits and cases, drawn in shuffled order.
        var rng = ZipfLCG(state: 0x0D1A_15EE_D000_0002)
        let pool = "0123456789abcdefABCDEF-_"
        let chars = Array(pool)
        var ids: [String] = []
        var seen = Set<String>()
        while ids.count < 3_000 {
            let length = 1 + rng.next(12)
            let id = String((0..<length).map { _ in chars[rng.next(chars.count)] })
            if seen.insert(id).inserted { ids.append(id) }
        }
        // Spread the ids over several terms in draw order (unsorted postings).
        var postings: [UInt32: [ImpactPosting]] = [:]
        for (n, id) in ids.enumerated() {
            postings[UInt32(n % 7), default: []].append(ImpactPosting(itemID: id, impact: Int32(1 + n % 13)))
        }
        let index = InvertedIndex(postings: postings, numDocs: ids.count)
        #expect(index.itemIDs == ids.sorted())
        #expect(zip(index.itemIDs, index.itemIDs.dropFirst()).allSatisfy { $0 < $1 })
        // Hits map back to the right ids: every item's exhaustive score equals
        // the impacts posted under its own id.
        let query: [(termID: UInt32, queryWeight: Int32)] = (0..<7).map { (UInt32($0), 1) }
        let all = index.exhaustiveScan(query: query, k: ids.count)
        #expect(all.count == ids.count)
        let expected = Dictionary(uniqueKeysWithValues: ids.enumerated().map { ($1, Float(1 + $0 % 13) / 100) })
        #expect(all.allSatisfy { expected[$0.itemID] == $0.impact })
    }

    /// Failure mode: the galloping seek lands on a different posting than a
    /// linear scan, the block index drifts from `position / 128`, or the
    /// binary-searched block lookup picks a different block than the linear
    /// walk, at a block boundary, between postings, or past the end.
    @Test("seek and blockMaxContribution match the linear reference at every target")
    func cursorMatchesLinearReference() {
        // 12 full blocks plus a partial one; ordinals are the even numbers from 2,
        // so 0 and 1 fall before the list and every odd number between postings.
        let count = invertedIndexBlockSize * 12 + 37
        let postings = (0..<count).map {
            OrdinalPosting(ordinal: ItemOrdinal($0 * 2 + 2), impact: Int32(1 + ($0 * 37) % 97))
        }
        var blockMax: [Int32] = []
        var blockLastOrdinal: [ItemOrdinal] = []
        for start in stride(from: 0, to: count, by: invertedIndexBlockSize) {
            let block = postings[start..<min(start + invertedIndexBlockSize, count)]
            blockMax.append(block.map(\.impact).max()!)
            blockLastOrdinal.append(block.last!.ordinal)
        }
        func cursor() -> PostingCursor {
            PostingCursor(termID: 0, termUB: 97, queryWeight: 3, postings: postings,
                          blockMax: blockMax, blockLastOrdinal: blockLastOrdinal)
        }
        func linearSeek(from start: Int, to target: ItemOrdinal) -> Int {
            var p = start
            while p < count && postings[p].ordinal < target { p += 1 }
            return p
        }
        func linearBlockMax(_ target: ItemOrdinal) -> Int64 {
            for (i, last) in blockLastOrdinal.enumerated() where last >= target { return Int64(blockMax[i]) * 3 }
            return 0
        }
        // Before the list, every posting, every gap, and past the end.
        let targets = (0...(count * 2 + 4)).map { ItemOrdinal($0) }

        // One cursor seeking forward through every target, as the WAND loop does.
        var chained = cursor()
        for target in targets {
            #expect(chained.blockMaxContribution(at: target) == linearBlockMax(target), "chained bound \(target)")
            let expected = linearSeek(from: chained.position, to: target)
            chained.seek(to: target)
            #expect(chained.position == expected, "chained seek \(target)")
            #expect(chained.blockIndex == chained.position / invertedIndexBlockSize)
        }
        // A fresh cursor per target: the longest gallop from the head.
        for target in targets {
            var fresh = cursor()
            #expect(fresh.blockMaxContribution(at: target) == linearBlockMax(target), "fresh bound \(target)")
            fresh.seek(to: target)
            #expect(fresh.position == linearSeek(from: 0, to: target), "fresh seek \(target)")
            #expect(fresh.blockIndex == fresh.position / invertedIndexBlockSize)
        }
        // advance keeps the block index across every boundary.
        var walker = cursor()
        while !walker.isExhausted {
            walker.advance()
            #expect(walker.blockIndex == walker.position / invertedIndexBlockSize)
        }
    }

    /// Failure mode: a block lookup that walks the block list from block 0 (or
    /// any lookup linear in the block count) makes the 40-term query's boundary
    /// comparisons exceed lookups × (⌈log2(maxBlocks)⌉ + 1), the most binary
    /// searches can make; the looser steps × terms × (⌈log2(maxBlocks)⌉ + 1)
    /// bound is asserted too. Counts, not time, so the guard is deterministic.
    @Test("a 40-term BMW query's block comparisons stay within the logarithmic bound")
    func longQueryBoundaryComparisonsAreLogarithmic() async throws {
        let index = try await ZipfCorpus.built.value.index
        var rng = ZipfLCG(state: ZipfCorpus.seed ^ 0x40)
        let terms = rng.queryTerms(40, termCount: ZipfCorpus.termCount)
        let query = ZipfCorpus.query(terms)
        let (counted, uncounted) = try await runCPUBoundTestWork {
            (index._testTopKCounting(query: query, k: 10, algorithm: .blockMaxWand),
             hitKey(index.topK(query: query, k: 10, algorithm: .blockMaxWand)))
        }
        #expect(hitKey(counted.hits) == uncounted)
        // Longest list in the query: term t has min(20,000, 30,000 / (t + 1)) postings.
        let longest = terms.map { min(ZipfCorpus.docCount, 30_000 / (Int($0) + 1)) }.max()!
        let maxBlocks = (longest + invertedIndexBlockSize - 1) / invertedIndexBlockSize
        var log2Ceil = 0
        while (1 << log2Ceil) < maxBlocks { log2Ceil += 1 }
        let bound = counted.postingSteps * terms.count * (log2Ceil + 1)
        // Per lookup: a binary search over at most maxBlocks blocks probes at
        // most ⌈log2(maxBlocks)⌉ + 1 of them; a walk from block 0 averages more.
        let perLookupBound = counted.blockLookups * (log2Ceil + 1)
        print("BM25-BMW cost guard: steps \(counted.postingSteps), lookups \(counted.blockLookups), boundary comparisons \(counted.boundaryComparisons), bound \(bound), per-lookup bound \(perLookupBound), maxBlocks \(maxBlocks)")
        #expect(counted.postingSteps > 0)
        #expect(counted.boundaryComparisons > 0)
        #expect(counted.boundaryComparisons <= bound, "comparisons \(counted.boundaryComparisons) > bound \(bound)")
        #expect(counted.boundaryComparisons <= perLookupBound,
                "comparisons \(counted.boundaryComparisons) > per-lookup bound \(perLookupBound)")
    }
}
