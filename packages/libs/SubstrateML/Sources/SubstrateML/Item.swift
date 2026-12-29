// Item.swift
//
// Part of pairwise association-rule mining; the overview is in AssociationRuleMining.swift.

import SubstrateTypes

/// A single (field, value) item — one cell of a row's 6-bit field
/// assignment, the unit antecedents and consequents are made of.
///
/// `Comparable` on the packed key `(field << 8) | value`, mirroring
/// `CooccurrenceKey`'s packed ordering so rule emission order is
/// fully specified.
public struct Item: Hashable, Comparable, Sendable, Codable {
    public let field: UInt8
    public let value: UInt8

    public init(field: UInt8, value: UInt8) {
        self.field = field
        self.value = value
    }

    /// Pack into a UInt16 for ordering.
    /// Layout (high → low): field:8 | value:8.
    @inlinable
    public var packed: UInt16 {
        return (UInt16(field) << 8) | UInt16(value)
    }

    public static func < (a: Item, b: Item) -> Bool {
        return a.packed < b.packed
    }
}
