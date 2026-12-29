// MatrixT+Access.swift

import Foundation

extension MatrixT {
    // MARK: - Access

    /// Returns the count for `key`, or 0 when the cell is absent.
    /// Binary search over the sorted entries.
    public func count(_ key: CausalityKey) -> Int64 {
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
