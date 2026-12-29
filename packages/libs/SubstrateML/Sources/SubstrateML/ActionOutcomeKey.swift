// ActionOutcomeKey.swift
//
// Part of the action-outcome matrix; the overview is in ActionOutcomeMatrix.swift.

import Foundation
import SubstrateTypes

public struct ActionOutcomeKey: Hashable, Comparable, Sendable {
    public let actionKind: UInt8
    public let outcomeCategory: UInt8

    public init(actionKind: UInt8, outcomeCategory: UInt8) {
        precondition(actionKind < 64,
                     "action_kind must fit in 6 bits (bitmap field o07)")
        precondition(outcomeCategory < 64,
                     "outcome_category must fit in 6 bits (bitmap field o08)")
        self.actionKind = actionKind
        self.outcomeCategory = outcomeCategory
    }

    @inlinable
    public var packed: UInt16 {
        return (UInt16(actionKind) << 8) | UInt16(outcomeCategory)
    }

    public static func < (lhs: ActionOutcomeKey, rhs: ActionOutcomeKey) -> Bool {
        return lhs.packed < rhs.packed
    }
}
