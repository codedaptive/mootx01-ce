import Foundation

/// One row's anomaly score. `score` sums the row's per-column anomaly signals;
/// a higher score marks a more anomalous row.
public struct RowAnomalyScore: Sendable, Equatable {
    /// Zero-based index of the row in the input array.
    public let rowIndex: Int
    /// Sum of per-column anomaly signals for this row, in f64.
    public let score: Double

    public init(rowIndex: Int, score: Double) {
        self.rowIndex = rowIndex
        self.score = score
    }
}
