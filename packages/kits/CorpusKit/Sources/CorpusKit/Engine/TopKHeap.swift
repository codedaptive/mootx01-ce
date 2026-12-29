// TopKHeap.swift
//
// Bounded min-heap that collects the WAND / BMW top-k.

// MARK: - TopKHeap (internal)

/// Bounded min-heap for WAND top-k collection.
///
/// Keeps the k best (score DESC, ordinal ASC) entries seen so far.
/// The root is always the WEAKEST element (smallest score; on tie, largest ordinal).
/// Eviction key: (score ASC, ordinal DESC) → evicts the worst element when full.
/// Ordinals order exactly as item ids do, so this is the item_id tie-break.
struct TopKHeap {
    typealias Entry = (ordinal: ItemOrdinal, score: Int64)
    var entries: [Entry]
    let capacity: Int

    init(capacity: Int, population: Int) {
        self.capacity = capacity
        entries = []
        // k can saturate at Int.max, but the heap never holds more than the index's items.
        entries.reserveCapacity(min(capacity, population) + 1)
    }

    /// The minimum score in the current top-k (0 if heap has fewer than k entries).
    var minScore: Int64 { entries.first?.score ?? 0 }

    /// True if the given (score, ordinal) would enter the top-k.
    /// Condition: score > threshold, OR (score == threshold AND ordinal < current worst ordinal).
    private func wouldEnter(score: Int64, ordinal: ItemOrdinal, threshold: Int64) -> Bool {
        guard entries.count >= capacity else { return true }
        if score > threshold { return true }
        if score == threshold {
            // Replace only if this ordinal is smaller than the weakest at that score.
            guard let worst = worstOrdinal(at: score) else { return false }
            return ordinal < worst
        }
        return false
    }

    private func worstOrdinal(at score: Int64) -> ItemOrdinal? {
        // Among heap entries with the given score, find the largest ordinal (the weakest).
        entries.filter { $0.score == score }.map(\.ordinal).max()
    }

    /// Offer a candidate. Updates threshold if the heap fills up or improves.
    mutating func offer(ordinal: ItemOrdinal, score: Int64, threshold: inout Int64) {
        if entries.count < capacity {
            entries.append((ordinal, score))
            siftUp(entries.count - 1)
            if entries.count == capacity { threshold = minScore }
        } else if wouldEnter(score: score, ordinal: ordinal, threshold: threshold) {
            entries[0] = (ordinal, score)
            siftDown(0)
            threshold = minScore
        }
    }

    /// Return all entries sorted (score DESC, ordinal ASC).
    func sorted() -> [(ordinal: ItemOrdinal, score: Int64)] {
        entries.sorted {
            if $0.score != $1.score { return $0.score > $1.score }
            return $0.ordinal < $1.ordinal
        }
    }

    // Heap is a min-heap on (score ASC, id DESC) — so root = weakest candidate.
    private func isWeaker(_ a: Entry, _ b: Entry) -> Bool {
        if a.score != b.score { return a.score < b.score }
        return a.ordinal > b.ordinal  // larger ordinal = weaker
    }

    private mutating func siftUp(_ i: Int) {
        var idx = i
        while idx > 0 {
            let parent = (idx - 1) / 2
            if isWeaker(entries[idx], entries[parent]) {
                entries.swapAt(idx, parent)
                idx = parent
            } else { break }
        }
    }

    private mutating func siftDown(_ start: Int) {
        var i = start
        let n = entries.count
        while true {
            let l = 2 * i + 1, r = 2 * i + 2
            var weakest = i
            if l < n && isWeaker(entries[l], entries[weakest]) { weakest = l }
            if r < n && isWeaker(entries[r], entries[weakest]) { weakest = r }
            if weakest == i { break }
            entries.swapAt(i, weakest)
            i = weakest
        }
    }
}
