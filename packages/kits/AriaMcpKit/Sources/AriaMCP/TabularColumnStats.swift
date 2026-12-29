import AriaMCPWire
import Foundation

/// Per-column statistics for one column in an S6 dataset stats result.
public struct TabularColumnStats: Sendable {
    public let name: String
    public let count: Int
    public let nulls: Int
    public let distinct: Int
    /// Numeric stats; nil for text columns.
    public let min: String?
    public let max: String?
    public let mean: String?
    public let stddev: String?

    public init(name: String, count: Int, nulls: Int, distinct: Int,
                min: String? = nil, max: String? = nil,
                mean: String? = nil, stddev: String? = nil) {
        self.name = name; self.count = count; self.nulls = nulls
        self.distinct = distinct; self.min = min; self.max = max
        self.mean = mean; self.stddev = stddev
    }
}
