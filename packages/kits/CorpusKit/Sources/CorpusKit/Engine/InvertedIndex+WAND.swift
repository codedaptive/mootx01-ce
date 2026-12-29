// InvertedIndex+WAND.swift
//
// The WAND top-k loop of `InvertedIndex` (§2.3).

extension InvertedIndex {

    // MARK: - WAND core (§2.3)

    static func runWAND(
        _ cursors: inout [PostingCursor], k: Int, population: Int, isLive: (ItemOrdinal) -> Bool
    ) -> [TopKHeap.Entry] {
        // Min-heap of capacity k: root = worst (smallest score, largest id).
        // Eviction key: (score ASC, id DESC) — so we always remove the weakest entry.
        var heap = TopKHeap(capacity: k, population: population)
        var threshold: Int64 = 0
        // 1. Cursors in (current_id ASC, term_id ASC) order, exhausted ones
        // dropped; every move below restores the order incrementally.
        Self.orderCursors(&cursors)

        while !cursors.isEmpty {
            // 2. Find pivot: smallest prefix whose cumulative UB > threshold (strict >).
            guard let (pivotIdx, pivotOrdinal) = findPivot(cursors: cursors, threshold: threshold) else {
                break // no doc can beat threshold
            }

            // 3. Alignment check.
            if cursors[0].currentOrdinal == pivotOrdinal {
                // All lists before pivot are aligned on pivot_doc → score it fully.
                let aligned = Self.alignedCount(cursors, pivotOrdinal: pivotOrdinal)
                let score = scoreAligned(&cursors, pivotOrdinal: pivotOrdinal)
                if isLive(pivotOrdinal) {
                    heap.offer(ordinal: pivotOrdinal, score: score, threshold: &threshold)
                }
                Self.reorderPrefix(&cursors, count: aligned)
            } else {
                // Advance the list with smallest term_id among those before pivot
                // that are not yet at pivot_id.
                let pickIdx = choosAdvanceIndex(cursors: cursors, pivotIdx: pivotIdx, pivotOrdinal: pivotOrdinal)
                cursors[pickIdx].seek(to: pivotOrdinal)
                Self.reinsert(&cursors, at: pickIdx)
            }
        }

        return heap.sorted()
    }
}
