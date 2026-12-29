// InvertedIndex+Cursors.swift
//
// Cursor building, pivot finding, aligned scoring and the advance pick shared
// by the WAND and BMW loops of `InvertedIndex`.

extension InvertedIndex {

    // MARK: - Shared WAND / BMW helpers

    func buildCursors(for query: [(termID: UInt32, queryWeight: Int32)]) -> [PostingCursor] {
        var cursors = [PostingCursor]()
        for (termID, qw) in query {
            guard let posts = sortedPostings[termID], !posts.isEmpty else { continue }
            let maxImp = globalMaxImpact[termID] ?? 0
            let ub = Int32(min(Int64(maxImp) * Int64(qw), Int64(Int32.max)))
            let bm = blockMaxImpacts[termID] ?? []
            let bl = blockLastOrdinals[termID] ?? []
            cursors.append(PostingCursor(
                termID: termID,
                termUB: ub,
                queryWeight: qw,
                postings: posts,
                blockMax: bm,
                blockLastOrdinal: bl
            ))
        }
        return cursors
    }

    /// Find the pivot: smallest prefix index where cumulative UB > threshold.
    /// Returns (pivotIdx, pivot_item_id) or nil if no pivot found.
    static func findPivot(
        cursors: [PostingCursor],
        threshold: Int64
    ) -> (Int, ItemOrdinal)? {
        var acc: Int64 = 0
        for (i, cursor) in cursors.enumerated() {
            guard let cid = cursor.currentOrdinal else { continue }
            acc += Int64(cursor.termUB)
            if acc > threshold {
                return (i, cid)
            }
        }
        return nil
    }

    /// Score pivot_id: sum up query_weight * impact for all lists aligned on pivot_id.
    /// Advances those lists past pivot_id.
    static func scoreAligned(_ cursors: inout [PostingCursor], pivotOrdinal: ItemOrdinal) -> Int64 {
        var score: Int64 = 0
        for i in 0..<cursors.count {
            if cursors[i].currentOrdinal == pivotOrdinal {
                score += Int64(cursors[i].queryWeight) * Int64(cursors[i].currentImpact)
                cursors[i].advance()
            }
        }
        return score
    }

    /// PIN (§2.4.3): among lists positioned strictly before pivot (current_id < pivot_id),
    /// return the index with the smallest term_id.
    static func choosAdvanceIndex(
        cursors: [PostingCursor],
        pivotIdx: Int,
        pivotOrdinal: ItemOrdinal
    ) -> Int {
        // All lists before pivotIdx have current_id <= pivot_id by sort invariant.
        // We want those with current_id < pivot_id (need advancing).
        var bestIdx = 0
        var found = false
        for i in 0..<pivotIdx {
            guard let cid = cursors[i].currentOrdinal, cid < pivotOrdinal else { continue }
            if !found || cursors[i].termID < cursors[bestIdx].termID {
                bestIdx = i
                found = true
            }
        }
        // If none found (all at pivot_id), pick the first one anyway (degenerate case).
        return found ? bestIdx : 0
    }
}
