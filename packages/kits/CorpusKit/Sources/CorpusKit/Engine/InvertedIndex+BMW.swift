// InvertedIndex+BMW.swift
//
// The Block-Max WAND top-k loop of `InvertedIndex` (§2.7) and its block bounds.

extension InvertedIndex {

    // MARK: - Block-Max WAND core (§2.7)

    static func runBMW(
        _ cursors: inout [PostingCursor], k: Int, population: Int, isLive: (ItemOrdinal) -> Bool
    ) -> [TopKHeap.Entry] {
        var heap = TopKHeap(capacity: k, population: population)
        var threshold: Int64 = 0
        // 1. Ordered, exhausted dropped, order kept incrementally (same as WAND).
        Self.orderCursors(&cursors)

        while !cursors.isEmpty {
            // 2. Find pivot (same as WAND, uses global UB).
            guard let (pivotIdx, pivotOrdinal) = findPivot(cursors: cursors, threshold: threshold) else {
                break
            }

            // 3. Block-max refinement over the EXTENDED pivot prefix: every list
            // after the pivot that already sits on the pivot document contributes
            // to that document, so it belongs inside the block bound; the first
            // list after the extended prefix is then strictly past the pivot,
            // which keeps the skip target below strictly ahead of the pivot
            // (termination).
            var prefixEnd = pivotIdx
            while prefixEnd + 1 < cursors.count, cursors[prefixEnd + 1].currentOrdinal == pivotOrdinal {
                prefixEnd += 1
            }
            let blockUB = computeBlockUB(cursors: cursors, pivotIdx: prefixEnd, pivotOrdinal: pivotOrdinal)
            if blockUB <= threshold {
                // No document in [pivot, min block boundary] can beat the threshold
                // from the prefix lists alone. The skip target is the smaller of
                // (min block boundary + 1) and the current document of the first
                // list past the prefix: documents from that position on may draw
                // on that list, so the prefix lists must not jump over it (a list
                // carried past a live candidate scores it later WITHOUT its
                // contribution, or misses it outright). Every prefix list moves to
                // the target; a list left behind would re-derive the same bound on
                // the next iteration.
                var nextTarget = nextBlockTarget(cursors: cursors, pivotIdx: prefixEnd, pivotOrdinal: pivotOrdinal)
                if prefixEnd + 1 < cursors.count, let after = cursors[prefixEnd + 1].currentOrdinal,
                   after < nextTarget {
                    nextTarget = after
                }
                for i in 0...prefixEnd {
                    if let cid = cursors[i].currentOrdinal, cid < nextTarget {
                        cursors[i].seek(to: nextTarget)
                    }
                }
                Self.reorderPrefix(&cursors, count: prefixEnd + 1)
                continue
            }

            // 4. Alignment check (same as WAND).
            if cursors[0].currentOrdinal == pivotOrdinal {
                let aligned = Self.alignedCount(cursors, pivotOrdinal: pivotOrdinal)
                let score = scoreAligned(&cursors, pivotOrdinal: pivotOrdinal)
                if isLive(pivotOrdinal) {
                    heap.offer(ordinal: pivotOrdinal, score: score, threshold: &threshold)
                }
                Self.reorderPrefix(&cursors, count: aligned)
            } else {
                let pickIdx = choosAdvanceIndex(cursors: cursors, pivotIdx: pivotIdx, pivotOrdinal: pivotOrdinal)
                cursors[pickIdx].seek(to: pivotOrdinal)
                Self.reinsert(&cursors, at: pickIdx)
            }
        }

        return heap.sorted()
    }

    /// Compute block-level upper bound at pivot_id.
    private static func computeBlockUB(
        cursors: [PostingCursor],
        pivotIdx: Int,
        pivotOrdinal: ItemOrdinal
    ) -> Int64 {
        var ub: Int64 = 0
        for i in 0...pivotIdx {
            guard let cid = cursors[i].currentOrdinal, cid <= pivotOrdinal else { continue }
            ub += cursors[i].blockMaxContribution(at: pivotOrdinal)
        }
        return ub
    }

    /// Compute the seek target for BMW block-skip: 1 + min block-last ordinal
    /// among involved lists, the first item after the minimum block boundary
    /// covering the pivot (§2.7); the pivot + 1 when no involved list has a block
    /// covering it. Ordinals are below UInt32.max (`init`), so + 1 cannot overflow.
    private static func nextBlockTarget(
        cursors: [PostingCursor],
        pivotIdx: Int,
        pivotOrdinal: ItemOrdinal
    ) -> ItemOrdinal {
        // Find min block-last ordinal across involved lists (current <= pivot).
        var minLast: ItemOrdinal? = nil
        for i in 0...pivotIdx {
            guard let cid = cursors[i].currentOrdinal, cid <= pivotOrdinal else { continue }
            // Block last ordinal covering the pivot in this list.
            if let blockIdx = cursors[i].coveringBlock(for: pivotOrdinal) {
                let lastOrdinal = cursors[i].blockLastOrdinal[blockIdx]
                if minLast == nil || lastOrdinal < minLast! {
                    minLast = lastOrdinal
                }
            }
        }
        return (minLast ?? pivotOrdinal) + 1
    }
}
