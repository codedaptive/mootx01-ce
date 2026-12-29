import Foundation
import GeniusLocusKit
import LocusKit

/// The sequence slot: what rows are ordered by, where they split into
/// units, and the order units are read in.
public struct ComposedSequence: Sendable, Equatable, Codable {
    /// The row order (`ComposedRecallOperators.order`), always oldest first so
    /// `split` reads rows in time.
    public let key: SequenceKey
    /// Where rows split into units (`ComposedRecallOperators.split`).
    public let split: SplitRule
    /// The unit time units are ordered by (`ComposedRecallOperators.orderUnits`).
    public let unitOrder: UnitOrder
    /// Units newest first (the order `pick` expects) when true.
    public let newestFirst: Bool

    /// A sequence slot.
    public init(key: SequenceKey, split: SplitRule, unitOrder: UnitOrder, newestFirst: Bool) {
        self.key = key
        self.split = split
        self.unitOrder = unitOrder
        self.newestFirst = newestFirst
    }
}
