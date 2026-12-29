import Foundation

// MARK: - Internal structures (not public — DenseIndex seam is the surface)

/// One band's hash table. Maps substring bit-value → sorted list of record
/// slots.
///
/// Each slot stands for one full VectorRecordKey (not just itemID), so two
/// distinct vectors that share the same itemID but differ in vectorIndex or
/// modelID are both retained as separate posting-list entries.
///
/// The ids in each posting list are kept sorted ascending (§1.2 invariant):
/// candidate enumeration is then deterministic regardless of Swift Dictionary
/// iteration order.
struct SubstringTable: Sendable {
    /// key: substring bit-value as UInt64, value: record SLOTS sorted
    /// ascending. A slot is the index's own dense integer for a record
    /// (`MIHIndex.slotKeys`). Postings hold slots rather than the
    /// VectorRecordKey itself: a key is three strings, and hashing and comparing
    /// them for every candidate dominated search cost. A slot is one integer
    /// compare and one array read.
    var map: [UInt64: [Int32]] = [:]

    /// Insert `slot` into the posting list for `key`, maintaining sort order.
    mutating func insert(key: UInt64, slot: Int32) {
        if map[key] == nil { map[key] = [] }
        let idx = lowerBound(in: map[key]!, for: slot)
        map[key]!.insert(slot, at: idx)
    }

    /// Remove `slot` from the posting list for `key`.
    /// Drops the entry entirely if the posting list becomes empty
    /// (§1.5 note).
    mutating func remove(key: UInt64, slot: Int32) {
        // Works in place through the subscript: a local binding of the list would
        // hold a second reference, forcing the removal to copy the whole posting
        // list. Binary search finds the slot; the key is dropped when the list empties.
        guard map[key]?.isEmpty == false else { return }
        let idx = lowerBound(in: map[key]!, for: slot)
        guard idx < map[key]!.count, map[key]![idx] == slot else { return }
        map[key]!.remove(at: idx)
        if map[key]!.isEmpty { map[key] = nil }
    }
}

/// Binary search lower-bound: index at which `target` should be inserted
/// to keep `arr` sorted ascending (slot order).
private func lowerBound(in arr: [Int32], for target: Int32) -> Int {
    var lo = 0, hi = arr.count
    while lo < hi {
        let mid = lo + (hi - lo) / 2
        if arr[mid] < target { lo = mid + 1 } else { hi = mid }
    }
    return lo
}
