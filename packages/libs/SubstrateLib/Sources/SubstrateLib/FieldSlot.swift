// FieldSlot.swift
//
// One declared field slot of a bitmap column, with its nested `Column`.

/// One declared field-slot in a bitmap column: where the field lives
/// (column, shift, width), its human label, and — the part that makes
/// corruption unrepresentable — its set of legal values. An empty
/// `legalValues` means "any value that fits the width" (used by basis
/// fields whose combinations the automaton governs rather than an
/// enumerated set).
public struct FieldSlot: Hashable, Sendable {
    public enum Column: UInt8, Sendable, Hashable {
        case adjective, operational, provenance
    }
    public let column: Column
    public let shift: Int
    public let width: Int
    public let label: String
    public let legalValues: Set<Int64>

    public init(column: Column, shift: Int, width: Int, label: String,
                legalValues: Set<Int64> = []) {
        self.column = column
        self.shift = shift
        self.width = width
        self.label = label
        self.legalValues = legalValues
    }

    /// The maximum value the width can hold (exclusive upper bound is
    /// `1 << width`). A field of width w holds [0, 2^w).
    public var capacity: Int64 { width >= 63 ? Int64.max : (Int64(1) << width) }

    /// The bits this slot occupies in its column, as a mask. Used by the
    /// vocabulary validator to detect overlap.
    public var bitMask: UInt64 {
        if width <= 0 { return 0 }
        if width >= 64 { return ~UInt64(0) }
        return ((UInt64(1) << width) - 1) << shift
    }

    /// Whether `value` is admissible for this slot: it must fit the
    /// width, and — if the slot enumerates legal values — be one of them.
    public func admits(value: Int64) -> Bool {
        if value < 0 || value >= capacity { return false }
        if legalValues.isEmpty { return true }
        return legalValues.contains(value)
    }
}
