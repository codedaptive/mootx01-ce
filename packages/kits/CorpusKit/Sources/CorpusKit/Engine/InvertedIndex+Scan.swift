// InvertedIndex+Scan.swift
//
// Exact DAAT scans of `InvertedIndex`: the exhaustive oracle and the
// scope-first top-k.

extension InvertedIndex {

    public func exhaustiveScan(
        query: [(termID: UInt32, queryWeight: Int32)],
        k: Int
    ) -> [SparseHit] {
        guard k > 0, !query.isEmpty else { return [] }

        var scores = [ItemOrdinal: Int64]()
        for (termID, qw) in query {
            guard let posts = sortedPostings[termID] else { continue }
            for posting in posts {
                let contribution = Int64(qw) * Int64(posting.impact)
                scores[posting.ordinal, default: 0] += contribution
            }
        }
        return rankedScores(scores, k: k)
    }

    public func scopedTopK(
        query: [(termID: UInt32, queryWeight: Int32)],
        k: Int,
        isAllowed: (String) -> Bool
    ) -> [SparseHit] {
        guard k > 0, !query.isEmpty else { return [] }
        var scores = [ItemOrdinal: Int64]()
        for (termID, qw) in query {
            guard let posts = sortedPostings[termID] else { continue }
            // The admission predicate speaks item ids; map at the boundary.
            for posting in posts where isAllowed(itemIDs[Int(posting.ordinal)]) {
                scores[posting.ordinal, default: 0] += Int64(qw) * Int64(posting.impact)
            }
        }
        return rankedScores(scores, k: k)
    }

    private func rankedScores(_ scores: [ItemOrdinal: Int64], k: Int) -> [SparseHit] {
        var sorted = scores.filter { $0.value > 0 }.sorted {
            if $0.value != $1.value { return $0.value > $1.value }
            return $0.key < $1.key
        }
        if sorted.count > k { sorted.removeLast(sorted.count - k) }
        return sorted.map {
            SparseHit(itemID: itemIDs[Int($0.key)], impact: Float($0.value) / Float(invertedIndexQuantScale))
        }
    }
}
