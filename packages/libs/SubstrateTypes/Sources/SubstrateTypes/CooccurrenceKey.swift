// CooccurrenceKey.swift

import Foundation

/// Canonical key for an O-matrix cell, packed into a UInt32 with
/// four 8-bit lanes: fieldI | valueI | fieldJ | valueJ (high → low).
/// Field indices and values are validated to 0..63 (6 bits, I-15)
/// at construction; the upper 2 bits of each lane are always zero.
public struct CooccurrenceKey: Hashable, Comparable, Sendable {
    /// Index of the first field, 0..63.
    public let fieldI: UInt8
    /// Value of the first field, 0..63.
    public let valueI: UInt8
    /// Index of the second field, 0..63.
    public let fieldJ: UInt8
    /// Value of the second field, 0..63.
    public let valueJ: UInt8

    /// Builds a key. Traps unless every field index and value is below 64.
    public init(fieldI: UInt8, valueI: UInt8, fieldJ: UInt8, valueJ: UInt8) {
        precondition(fieldI < 64 && fieldJ < 64,
                     "field index must fit in 6 bits")
        precondition(valueI < 64 && valueJ < 64,
                     "field value must fit in 6 bits (I-15)")
        self.fieldI = fieldI
        self.valueI = valueI
        self.fieldJ = fieldJ
        self.valueJ = valueJ
    }

    /// Pack into a UInt32 for compact storage and ordering.
    /// Layout (high → low): fieldI:8 | valueI:8 | fieldJ:8 | valueJ:8.
    @inlinable
    public var packed: UInt32 {
        return (UInt32(fieldI) << 24)
             | (UInt32(valueI) << 16)
             | (UInt32(fieldJ) << 8)
             | (UInt32(valueJ))
    }

    /// Orders keys by their packed value, which is the canonical entry order.
    public static func < (a: CooccurrenceKey, b: CooccurrenceKey) -> Bool {
        return a.packed < b.packed
    }
}
