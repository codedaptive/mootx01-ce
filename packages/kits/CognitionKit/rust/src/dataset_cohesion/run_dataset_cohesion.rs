//! The DatasetCohesion scorer's entry point.

use super::make_anomaly_signal::make_anomaly_signal;
use super::{DatasetCohesionOutput, DatasetColumnValue, RowAnomalyScore};

/// One column's anomaly signal: scores a value against that column's statistics.
type ColumnSignal = Box<dyn Fn(&DatasetColumnValue) -> f64>;

/// Run the column-value anomaly scorer.
///
/// - `rows`: Rows to score. Each row is a slice of column values. All rows
///   should have the same length (equal to column count). Column indices are
///   implicit: `rows[i][j]` is the value of column j in row i.
/// - `top_n`: Maximum number of anomaly rows to return.
/// - `max_rows`: Maximum rows to score. Rows at indices ≥ `max_rows` are
///   skipped. Pass `SCAN_CAP` for the standard limit.
///
/// Returns empty output if `rows` is empty.
pub fn run_dataset_cohesion(
    rows: &[Vec<DatasetColumnValue>],
    top_n: usize,
    max_rows: usize,
) -> DatasetCohesionOutput {
    let row_count = rows.len().min(max_rows);
    if row_count == 0 {
        return DatasetCohesionOutput {
            top_anomalies: vec![],
            rows_scored: 0,
        };
    }

    let scored_rows = &rows[..row_count];
    let column_count = scored_rows.first().map(|r| r.len()).unwrap_or(0);
    if column_count == 0 {
        return DatasetCohesionOutput {
            top_anomalies: vec![],
            rows_scored: row_count,
        };
    }

    // One anomaly-signal closure per column, built from that column's statistics.
    let column_signals: Vec<ColumnSignal> = (0..column_count)
        .map(|col_idx| {
            let col_values: Vec<&DatasetColumnValue> = scored_rows
                .iter()
                .map(|row| {
                    if col_idx < row.len() {
                        &row[col_idx]
                    } else {
                        // Row too short for this column index; treat as null.
                        // `Null` is a constant, so this is a 'static reference.
                        &DatasetColumnValue::Null
                    }
                })
                .collect();
            make_anomaly_signal(&col_values)
        })
        .collect();

    // Per-row score: sum of the column signals.
    let mut row_scores: Vec<RowAnomalyScore> = Vec::with_capacity(row_count);
    for (row_idx, row) in scored_rows.iter().enumerate() {
        let mut score = 0.0_f64;
        for col_idx in 0..column_count {
            let val = if col_idx < row.len() {
                &row[col_idx]
            } else {
                &DatasetColumnValue::Null
            };
            score += (column_signals[col_idx])(val);
        }
        row_scores.push(RowAnomalyScore { row_index: row_idx, score });
    }

    // Sort by score descending; tie-break by row_index ascending (deterministic).
    row_scores.sort_by(|a, b| {
        b.score.partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.row_index.cmp(&b.row_index))
    });
    row_scores.truncate(top_n);

    DatasetCohesionOutput {
        top_anomalies: row_scores,
        rows_scored: row_count,
    }
}
