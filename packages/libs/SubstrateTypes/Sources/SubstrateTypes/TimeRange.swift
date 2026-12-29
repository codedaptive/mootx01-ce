// TimeRange.swift
//

// Closed HLC interval [start, end]. Pure data; the MomentSummary
// primitive that consumes TimeRange windows lives in SubstrateML
// (SUBSTRATEML_SPEC § 5.11).

import Foundation

/// Closed HLC interval with both bounds inclusive.
public struct TimeRange: Sendable, Equatable {
    /// HLC lower bound, inclusive.
    public let start: HLC
    /// HLC upper bound, inclusive.
    public let end: HLC

    /// Creates a range. Traps when `end` precedes `start`.
    public init(start: HLC, end: HLC) {
        precondition(!(end < start), "TimeRange end must not precede start")
        self.start = start
        self.end = end
    }

    /// Returns true if the supplied HLC is within [start, end].
    public func contains(_ hlc: HLC) -> Bool {
        return !(hlc < start) && !(end < hlc)
    }
}
