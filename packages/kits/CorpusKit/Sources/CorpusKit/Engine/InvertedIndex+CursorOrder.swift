// InvertedIndex+CursorOrder.swift
//
// Keeps the WAND / BMW cursors in (current_id ASC, term_id ASC) order.

extension InvertedIndex {

    // MARK: - Cursor order

    /// Whether cursor `a` orders before cursor `b`: current_id ascending, then
    /// term_id ascending. Both must be live.
    private static func ordersBefore(_ a: PostingCursor, _ b: PostingCursor) -> Bool {
        let la = a.currentOrdinal!, lb = b.currentOrdinal!
        if la != lb { return la < lb }
        return a.termID < b.termID
    }

    /// Drop exhausted cursors and put the rest in (current_id, term_id) order.
    /// Run once per query; the loops then keep the order with `reinsert`.
    static func orderCursors(_ cursors: inout [PostingCursor]) {
        cursors.removeAll { $0.isExhausted }
        cursors.sort(by: ordersBefore)
    }

    /// Place the cursor at `i` among the cursors after it, which must be
    /// ordered: it is removed (dropped, if exhausted) and re-inserted into that
    /// suffix by binary search, BEFORE any cursor with an equal key, so equal
    /// keys keep their existing relative order (what a stable re-sort gives).
    /// After a single cursor moves forward this restores the whole order: the
    /// cursors before it order at or before its old key, so it only moves later.
    static func reinsert(_ cursors: inout [PostingCursor], at i: Int) {
        let moved = cursors.remove(at: i)
        guard !moved.isExhausted else { return }
        let landing = lowerBound(from: i, count: cursors.count) { !ordersBefore(cursors[$0], moved) }
        cursors.insert(moved, at: landing)
    }

    /// Restore the order after cursors in `0..<count` moved forward and every
    /// cursor from `count` on did not. Re-inserting from the back keeps the
    /// suffix ordered at each step, so the whole array ends ordered.
    static func reorderPrefix(_ cursors: inout [PostingCursor], count: Int) {
        for i in stride(from: count - 1, through: 0, by: -1) {
            reinsert(&cursors, at: i)
        }
    }

    /// Number of leading cursors sitting on `pivotOrdinal` (the lists `scoreAligned`
    /// advances, contiguous at the front when cursors[0] is on the pivot).
    static func alignedCount(_ cursors: [PostingCursor], pivotOrdinal: ItemOrdinal) -> Int {
        var n = 0
        while n < cursors.count, cursors[n].currentOrdinal == pivotOrdinal { n += 1 }
        return n
    }
}
