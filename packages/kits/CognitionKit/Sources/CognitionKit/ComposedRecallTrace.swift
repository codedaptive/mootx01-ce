import Foundation

/// How many ids or units each stage held.
public struct ComposedRecallTrace: Sendable, Equatable, Codable {
    /// Ids the gather slot produced.
    public let gathered: Int
    /// Rows the filter admitted (`boundRows`).
    public let bounded: Int
    /// Units the split produced.
    public let units: Int
    /// Units left after the threshold ops.
    public let afterThreshold: Int
    /// Units the pick returned.
    public let picked: Int

    /// A stage trace.
    public init(gathered: Int, bounded: Int, units: Int, afterThreshold: Int, picked: Int) {
        self.gathered = gathered
        self.bounded = bounded
        self.units = units
        self.afterThreshold = afterThreshold
        self.picked = picked
    }
}
