//! The DatasetCohesion scorer's output type.

use super::RowAnomalyScore;

/// Output of the DatasetCohesion column-anomaly scorer.
#[derive(Debug, Clone, PartialEq)]
pub struct DatasetCohesionOutput {
    /// Top anomaly rows sorted by score descending. Ties broken by `row_index`
    /// ascending (lower index ranks first among equal scores) for determinism.
    pub top_anomalies: Vec<RowAnomalyScore>,
    /// Number of rows that were scored (min(input row count, max_rows)).
    pub rows_scored: usize,
}
