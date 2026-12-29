//! `TabularStatsData`, a typed S6 dataset stats result.

use super::TabularColumnStats;

/// A typed S6 dataset stats result.
pub struct TabularStatsData {
    pub dataset_id: String,
    pub dataset_name: String,
    pub total_rows: usize,
    pub total_columns: usize,
    pub columns: Vec<TabularColumnStats>,
}
