// MatrixO+Access.swift

import Foundation

extension MatrixO {
    // MARK: - Access

    /// Returns the count for a key, zero if not present.
    public func count(_ key: CooccurrenceKey) -> Int64 {
        // Binary search.
        var lo = 0
        var hi = entries.count
        while lo < hi {
            let mid = (lo + hi) / 2
            let mk = entries[mid].key
            if mk == key { return entries[mid].count }
            if mk < key { lo = mid + 1 } else { hi = mid }
        }
        return 0
    }

    /// Number of stored cells.
    public var entryCount: Int {
        return entries.count
    }

    /// Sum of all cell counts. Uses wrapping addition, so overflow wraps
    /// rather than trapping.
    public var totalCount: Int64 {
        var sum: Int64 = 0
        for e in entries { sum &+= e.count }
        return sum
    }
}
