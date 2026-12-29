// MatrixT+ApplyPair.swift

import Foundation

extension MatrixT {
    /// Apply an ordered pair of rows to the matrix. `rowA` precedes
    /// `rowB` by `lagMinutes`. If the lag is out of range, no
    /// update is performed.
    public mutating func applyPair(
        delta: Int64,
        rowAFieldValues: [(field: UInt8, value: UInt8)],
        rowBFieldValues: [(field: UInt8, value: UInt8)],
        lagMinutes: Int
    ) {
        guard delta != 0 else { return }
        guard let bucket = Self.lagBucket(forMinutes: lagMinutes) else { return }
        for a in rowAFieldValues {
            for b in rowBFieldValues {
                let k = CausalityKey(
                    sourceField: a.field, sourceValue: a.value,
                    targetField: b.field, targetValue: b.value,
                    lagBucket: bucket)
                self.increment(k, by: delta)
            }
        }
    }
}
