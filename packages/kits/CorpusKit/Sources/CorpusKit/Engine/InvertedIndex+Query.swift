// InvertedIndex+Query.swift
//
// WAND / BMW top-k entry points of `InvertedIndex` and the algorithm selector.

extension InvertedIndex {

    // MARK: - Query algorithms

    /// Algorithm selector for top-k retrieval.
    public enum Algorithm: Sendable {
        /// WAND with global max-impact upper bounds (§2.3).
        case wand
        /// Block-Max WAND with per-block tighter upper bounds (§2.7).
        case blockMaxWand
    }

    public func topK(
        query: [(termID: UInt32, queryWeight: Int32)],
        k: Int,
        algorithm: Algorithm = .blockMaxWand
    ) -> [SparseHit] {
        guard k > 0, !query.isEmpty else { return [] }

        // Build cursors for all query terms that have posting lists.
        var cursors = buildCursors(for: query)
        guard !cursors.isEmpty else { return [] }
        return rankedHits(&cursors, k: k, algorithm: algorithm)
    }

    #if DEBUG
    /// `topK` with the cursors' work counted: the same hits, plus the block
    /// lookups, block boundary comparisons and cursor moves the query made.
    /// Test seam, not product API (DEBUG only).
    func _testTopKCounting(
        query: [(termID: UInt32, queryWeight: Int32)],
        k: Int,
        algorithm: Algorithm = .blockMaxWand
    ) -> (hits: [SparseHit], blockLookups: Int, boundaryComparisons: Int, postingSteps: Int) {
        guard k > 0, !query.isEmpty else { return ([], 0, 0, 0) }
        let counters = CursorCounters()
        var cursors = buildCursors(for: query)
        for i in cursors.indices { cursors[i].counters = counters }
        let hits = cursors.isEmpty ? [] : rankedHits(&cursors, k: k, algorithm: algorithm)
        return (hits, counters.blockLookups, counters.boundaryComparisons, counters.postingSteps)
    }
    #endif

    static func rank(
        _ cursors: inout [PostingCursor], k: Int, population: Int, algorithm: Algorithm,
        isLive: (ItemOrdinal) -> Bool
    ) -> [TopKHeap.Entry] {
        switch algorithm {
        case .wand: runWAND(&cursors, k: k, population: population, isLive: isLive)
        case .blockMaxWand: runBMW(&cursors, k: k, population: population, isLive: isLive)
        }
    }

    private func rankedHits(_ cursors: inout [PostingCursor], k: Int, algorithm: Algorithm) -> [SparseHit] {
        let results = Self.rank(&cursors, k: k, population: itemIDs.count, algorithm: algorithm) { _ in true }

        return results.filter { $0.score > 0 }.map { hit in
            SparseHit(itemID: itemIDs[Int(hit.ordinal)], impact: Float(hit.score) / Float(invertedIndexQuantScale))
        }
    }
}
