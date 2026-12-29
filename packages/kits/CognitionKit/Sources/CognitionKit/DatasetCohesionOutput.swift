import Foundation

/// Output of the DatasetCohesion column-anomaly scorer.
public struct DatasetCohesionOutput: Sendable, Equatable {
    /// Top anomaly rows, sorted by score descending. Ties break by row index
    /// ascending, so the output does not depend on dictionary iteration order.
    public let topAnomalies: [RowAnomalyScore]
    /// Number of rows scored (min(input row count, maxRows)).
    public let rowsScored: Int

    public init(topAnomalies: [RowAnomalyScore], rowsScored: Int) {
        self.topAnomalies = topAnomalies
        self.rowsScored = rowsScored
    }
}
