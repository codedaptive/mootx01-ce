struct PostingCursor {
    let termID: UInt32
    let termUB: Int32            // global max_impact * query_weight (upper bound)
    let queryWeight: Int32       // the query-side weight for this term
    let postings: [OrdinalPosting]
    // BMW augmentation
    let blockMax: [Int32]
    let blockMinDL: [Int32]
    let scorer: BM25TermScorer?
    let blockLastOrdinal: [ItemOrdinal]  // per-block last item ordinal, ascending (for skip)
    /// Current index into postings. Only grows.
    private(set) var position: Int = 0
    /// Invariant: `blockIndex == position / invertedIndexBlockSize`, the block
    /// holding the current posting. It only grows, like `position`. Every block
    /// before it ends at an ordinal below `currentOrdinal`, so the block covering
    /// any ordinal `>= currentOrdinal` is at `blockIndex` or later, and the block
    /// searches start there.
    private(set) var blockIndex: Int = 0
    #if DEBUG
    /// Test-only work counters (`InvertedIndex._testTopKCounting`); nil on
    /// every production query.
    var counters: CursorCounters?
    #endif

    /// Build a cursor at the head of `postings`.
    init(
        termID: UInt32,
        termUB: Int32,
        queryWeight: Int32,
        postings: [OrdinalPosting],
        blockMax: [Int32],
        blockLastOrdinal: [ItemOrdinal],
        blockMinDL: [Int32] = [],
        scorer: BM25TermScorer? = nil
    ) {
        self.termID = termID
        self.termUB = termUB
        self.queryWeight = queryWeight
        self.postings = postings
        self.scorer = scorer
        self.blockMinDL = blockMinDL
        self.blockMax = blockMax
        self.blockLastOrdinal = blockLastOrdinal
    }

    /// Ordinal of the item at the cursor position; nil if exhausted.
    var currentOrdinal: ItemOrdinal? {
        position < postings.count ? postings[position].ordinal : nil
    }

    /// Whether the cursor is exhausted (past the end of postings).
    var isExhausted: Bool { position >= postings.count }

    /// Impact at the current position (caller must check !isExhausted).
    var currentImpact: Int32 {
        let posting = postings[position]
        guard let scorer else { return posting.impact }
        return scorer.impact(tf: Int(posting.impact), length: max(0, Int(scorer.docLengths[Int(posting.ordinal)])))
    }

    /// Advance cursor past the current posting.
    mutating func advance() { move(to: position + 1) }

    /// Seek to the first posting whose ordinal >= target; never moves backward.
    ///
    /// Gallops from `position` with steps 1, 2, 4, … until a posting at or past
    /// `target` (or the end) brackets the landing index, then binary-searches the
    /// bracket. Lands on the same index a linear scan would, in
    /// O(log distance) comparisons.
    mutating func seek(to target: ItemOrdinal) {
        let count = postings.count
        guard position < count, postings[position].ordinal < target else { return }
        // postings[below] < target is known; `bound` is the first probe found at
        // or past target, or the end of the list.
        var below = position
        var step = 1
        var bound = count
        while below + step < count {
            if postings[below + step].ordinal < target {
                below += step
                step *= 2
            } else {
                bound = below + step
                break
            }
        }
        let landing = lowerBound(from: below + 1, count: bound) { postings[$0].ordinal >= target }
        move(to: landing)
    }

    /// Index of the block covering `ordinal`: the first block whose last
    /// ordinal is `>= ordinal`, or nil when `ordinal` is past every block.
    /// Searches from `blockIndex`; valid for any `ordinal >= currentOrdinal`
    /// (see the invariant).
    func coveringBlock(for ordinal: ItemOrdinal) -> Int? {
        #if DEBUG
        counters?.blockLookups += 1
        #endif
        let idx = lowerBound(from: blockIndex, count: blockLastOrdinal.count) {
            #if DEBUG
            counters?.boundaryComparisons += 1
            #endif
            return blockLastOrdinal[$0] >= ordinal
        }
        return idx < blockLastOrdinal.count ? idx : nil
    }

    /// Block max upper-bound contribution of this list at the given ordinal
    /// (`ordinal >= currentOrdinal`): the block-max impact of the block covering
    /// it, multiplied by the query weight; 0 past the last block.
    func blockMaxContribution(at ordinal: ItemOrdinal) -> Int64 {
        guard let blockIdx = coveringBlock(for: ordinal) else { return 0 }
        let bm = blockIdx < blockMax.count ? blockMax[blockIdx] : 0
        let bound = scorer?.bound(maxTF: bm, minDL: blockMinDL[blockIdx]) ?? bm
        return Int64(bound) * Int64(queryWeight)
    }

    /// Set `position` and keep `blockIndex` equal to its block.
    private mutating func move(to newPosition: Int) {
        #if DEBUG
        counters?.postingSteps += 1
        #endif
        position = newPosition
        blockIndex = newPosition / invertedIndexBlockSize
    }
}
