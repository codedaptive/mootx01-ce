import Foundation

/// Column-value anomaly scorer for dataset rows.
///
/// Distinct from the lexical `Contradiction` lens, which finds odd-one-out
/// drawers by content shingle similarity. This scorer works over the numeric
/// and categorical column values of one dataset, using robust statistics and
/// information-theoretic rarity.
///
/// ## Algorithm
///
/// ### Numeric columns: robust z-score
///
///     anomaly_signal(x) = |x - median| / (1.4826 × MAD)
///
///   where MAD = median(|x_i - median(x)|).
///
///   1.4826 is 1 / Φ⁻¹(0.75), where Φ is the standard normal CDF. For a normal
///   variable, scaled MAD ≈ σ. MAD is used instead of standard deviation
///   because it has a 50% breakdown point: one outlier cannot inflate the
///   spread estimate and mask other anomalies (std dev has 0%).
///
///   When scaled MAD = 0 (all non-null values identical), every anomaly signal
///   in that column is 0.0. The column cannot discriminate between rows.
///
/// ### Categorical columns: information-theoretic rarity
///
///     anomaly_signal(v) = -log₂(count(v) / total_non_null)
///
///   Rare values have high rarity (high anomaly signal). The uniform-rarity
///   bound is log₂(distinct_count). A value not seen during column statistics
///   (for example, a row beyond scanCap) gets signal 0.0.
///
/// ### Per-row score
///
///   score(row) = Σ_columns anomaly_signal(column_value_for_row)
///
///   Null values contribute 0.0. They are excluded from per-column statistics.
///
/// ### Float discipline
///
/// All arithmetic is Double (f64), including median, MAD, log2, and division.
/// No Float32 is used in this scorer.
public enum DatasetCohesion {

    /// Maximum rows processed per call.
    ///
    /// Work is O(rowsScored × columnCount). At 10,000 rows by 20 columns
    /// (200,000 operations) the scorer stays well under 10 ms on Apple Silicon.
    /// Rows beyond this cap are skipped silently, so the caller should sample
    /// larger datasets first.
    public static let scanCap: Int = 10_000

    /// Run the column-value anomaly scorer.
    ///
    /// - Parameters:
    ///   - rows: Rows to score. Each row is an array of column values. All rows
    ///     must have the same length (equal to the column count). Column indices
    ///     are implicit: `rows[i][j]` is the value of column j in row i.
    ///   - topN: Maximum number of anomaly rows to return. The actual count may
    ///     be less if `rows` is shorter.
    ///   - maxRows: Maximum rows to score. Rows at indices ≥ `maxRows` are
    ///     skipped. Defaults to `scanCap`.
    /// - Returns: Top-N anomaly rows (sorted score desc, row-index asc for ties)
    ///   and the count of rows scored.
    public static func run(
        rows: [[DatasetColumnValue]],
        topN: Int = 10,
        maxRows: Int = DatasetCohesion.scanCap
    ) -> DatasetCohesionOutput {
        let rowCount = min(rows.count, maxRows)
        guard rowCount > 0 else {
            return DatasetCohesionOutput(topAnomalies: [], rowsScored: 0)
        }

        let scoredRows = rows.prefix(rowCount)
        let columnCount = scoredRows.first?.count ?? 0
        guard columnCount > 0 else {
            return DatasetCohesionOutput(topAnomalies: [], rowsScored: rowCount)
        }

        // One anomaly-signal closure per column, built from that column's
        // statistics over the scanned rows and queried per cell.
        let columnSignals: [(DatasetColumnValue) -> Double] = (0..<columnCount).map { colIdx in
            let colValues = scoredRows.map { row -> DatasetColumnValue in
                colIdx < row.count ? row[colIdx] : .null
            }
            return makeAnomalySignal(for: colValues)
        }

        var rowScores: [RowAnomalyScore] = []
        rowScores.reserveCapacity(rowCount)
        for (rowIdx, row) in scoredRows.enumerated() {
            var score = 0.0
            for colIdx in 0..<columnCount {
                let val = colIdx < row.count ? row[colIdx] : .null
                score += columnSignals[colIdx](val)
            }
            rowScores.append(RowAnomalyScore(rowIndex: rowIdx, score: score))
        }

        rowScores.sort { a, b in
            if a.score != b.score { return a.score > b.score }
            return a.rowIndex < b.rowIndex
        }
        let topAnomalies = Array(rowScores.prefix(topN))

        return DatasetCohesionOutput(topAnomalies: topAnomalies, rowsScored: rowCount)
    }
}
