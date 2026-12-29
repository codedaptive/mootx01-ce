//! `DatasetStatsSnapshot`: the per-column aggregates of one dataset.

use std::collections::BTreeMap;

use uuid::Uuid;

use super::DatasetColumnStatsSnapshot;

#[derive(Debug, Clone, PartialEq)]
pub struct DatasetStatsSnapshot {
    pub dataset_id: Uuid,
    pub handle_memory_id: String,
    pub stats: BTreeMap<String, DatasetColumnStatsSnapshot>,
}
