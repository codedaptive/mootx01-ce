import Foundation

// MARK: - Bounded max-heap

/// Retains the best k (dist, vecHash, key) triples by
/// (dist ASC, vecHash ASC, key ASC).
///
/// Internally a binary max-heap ordered by (dist DESC, vecHash DESC,
/// key DESC), so the root is always the WORST retained element — the one
/// evicted when a strictly better candidate arrives.
///
/// §1.8 rule 4 (SPEC B-6): among codes tied at the boundary distance,
/// those with the smaller vecHash (FNV-1a content hash — stable across
/// estate provisionings, unlike item UUIDs) are kept; the full
/// VectorRecordKey — (itemID, vectorIndex, modelID, modelVersion) — is
/// the final backstop. Two vectors sharing the same itemID but differing
/// in vectorIndex or modelID are each retained independently — no collapse.
///
/// Eviction key: (dist DESC, vecHash DESC, key DESC) — evict largest
/// dist, then among ties the largest vecHash, then the largest key.
///
/// Storage is reserved for `min(capacity, population) + 1` elements: the
/// heap never holds more than the live population, and taking the min first
/// keeps the `+ 1` from overflowing when `capacity` is `Int.max`.
struct BoundedMaxHeap {
    let capacity: Int
    private(set) var elements: [(dist: Int, vecHash: UInt64, key: VectorRecordKey)] = []

    init(capacity: Int, population: Int) {
        self.capacity = capacity
        elements.reserveCapacity(min(capacity, population) + 1)
    }

    var size: Int { elements.count }

    /// Distance of the worst element (root). Only valid when size > 0.
    var worstDist: Int { elements[0].dist }

    /// Offer `(dist, vecHash, key)` to the heap.
    ///
    /// If not full: always insert.
    /// If full: insert only if the triple is strictly better than the
    /// current worst. "Better" = lexicographically smaller by
    /// (dist, vecHash, key).
    mutating func offer(dist: Int, vecHash: UInt64, key: VectorRecordKey) {
        if elements.count < capacity {
            elements.append((dist, vecHash, key))
            siftUp(from: elements.count - 1)
        } else {
            // Only replace if strictly better than the worst.
            let w = elements[0]
            let betterThanWorst: Bool
            if dist != w.dist {
                betterThanWorst = dist < w.dist
            } else if vecHash != w.vecHash {
                betterThanWorst = vecHash < w.vecHash
            } else {
                betterThanWorst = key < w.key
            }
            if !betterThanWorst { return }
            elements[0] = (dist, vecHash, key)
            siftDown(from: 0)
        }
    }

    /// Return results sorted (dist ASC, vecHash ASC, key ASC) — the
    /// oracle final order (SPEC B-6).
    func sortedAscending() -> [(dist: Int, vecHash: UInt64, key: VectorRecordKey)] {
        elements.sorted {
            if $0.dist != $1.dist { return $0.dist < $1.dist }
            if $0.vecHash != $1.vecHash { return $0.vecHash < $1.vecHash }
            return $0.key < $1.key
        }
    }

    // MARK: - Max-heap maintenance (ordered by (dist DESC, vecHash DESC, key DESC))

    /// Returns true if element at index i is "worse" (higher priority in
    /// the max-heap = larger (dist, vecHash, key)) than the element at j.
    private func isWorse(_ i: Int, _ j: Int) -> Bool {
        let a = elements[i], b = elements[j]
        if a.dist != b.dist { return a.dist > b.dist }
        if a.vecHash != b.vecHash { return a.vecHash > b.vecHash }
        return a.key > b.key
    }

    private mutating func siftUp(from start: Int) {
        var i = start
        while i > 0 {
            let parent = (i - 1) / 2
            if isWorse(i, parent) { elements.swapAt(i, parent); i = parent }
            else { break }
        }
    }

    private mutating func siftDown(from start: Int) {
        var i = start
        let n = elements.count
        while true {
            let l = 2 * i + 1, r = 2 * i + 2
            var top = i
            if l < n && isWorse(l, top) { top = l }
            if r < n && isWorse(r, top) { top = r }
            if top == i { break }
            elements.swapAt(i, top)
            i = top
        }
    }
}
