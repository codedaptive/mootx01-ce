// CausalityKey.swift

import Foundation

/// Canonical key for a T-matrix cell, packed into a UInt64. Field indices and
/// values fit in 6 bits each (the field-width floor I-15); lag
/// bucket fits in 3 bits (8 buckets, 0..7).
public struct CausalityKey: Hashable, Comparable, Sendable {
    /// Source field index, 0..63.
    public let sourceField: UInt8
    /// Source field value, 0..63.
    public let sourceValue: UInt8
    /// Target field index, 0..63.
    public let targetField: UInt8
    /// Target field value, 0..63.
    public let targetValue: UInt8
    /// Lag bucket index, 0..7 (see `MatrixT.bucketEdgesMinutes`).
    public let lagBucket: UInt8     // 0..7

    /// Builds a key. Traps when a field index or value is 64 or above,
    /// or when the lag bucket is 8 or above.
    public init(sourceField: UInt8, sourceValue: UInt8,
                targetField: UInt8, targetValue: UInt8,
                lagBucket: UInt8) {
        precondition(sourceField < 64 && targetField < 64,
                     "field index must fit in 6 bits")
        precondition(sourceValue < 64 && targetValue < 64,
                     "field value must fit in 6 bits (I-15)")
        precondition(lagBucket < 8,
                     "lag bucket must be 0..7")
        self.sourceField = sourceField
        self.sourceValue = sourceValue
        self.targetField = targetField
        self.targetValue = targetValue
        self.lagBucket = lagBucket
    }

    /// Pack into a UInt64 for compact storage and ordering.
    /// Layout (high → low):
    ///   sourceField:8 | sourceValue:8 | targetField:8 |
    ///   targetValue:8 | lagBucket:8 | unused:24
    @inlinable
    public var packed: UInt64 {
        return (UInt64(sourceField) << 56)
             | (UInt64(sourceValue) << 48)
             | (UInt64(targetField) << 40)
             | (UInt64(targetValue) << 32)
             | (UInt64(lagBucket)   << 24)
    }

    /// Orders keys by their packed value, which is the canonical entry order.
    public static func < (a: CausalityKey, b: CausalityKey) -> Bool {
        return a.packed < b.packed
    }
}
