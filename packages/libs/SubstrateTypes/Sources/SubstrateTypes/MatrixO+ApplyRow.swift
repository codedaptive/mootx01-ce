// MatrixO+ApplyRow.swift

import Foundation

extension MatrixO {
    /// Apply a row's (field, value) presence to the matrix.
    /// `delta` is +1 on capture, -1 on expunge.
    ///
    /// `fieldValues` is the row's list of (field_index, value)
    /// pairs for fields the row has assigned. Cookbook § 6.3:
    /// for each ordered pair (i, j) of fields the row has, with
    /// the corresponding values, increment O[(i, v_i), (j, v_j)]
    /// by delta. The reference iterates ordered pairs including
    /// i == j; implementations that skip the diagonal must
    /// document the deviation.
    public mutating func applyRow(delta: Int64,
                                   fieldValues: [(field: UInt8, value: UInt8)]) {
        guard delta != 0 else { return }
        for a in fieldValues {
            for b in fieldValues {
                let k = CooccurrenceKey(fieldI: a.field, valueI: a.value,
                                         fieldJ: b.field, valueJ: b.value)
                self.increment(k, by: delta)
            }
        }
    }
}
