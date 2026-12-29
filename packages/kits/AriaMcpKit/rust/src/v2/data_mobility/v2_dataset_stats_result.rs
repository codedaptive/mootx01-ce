//! `V2DatasetStatsResult`: a dataset's per-column statistics.

use std::collections::BTreeMap;

use uuid::Uuid;

use super::V2DatasetColumnStats;

#[derive(Debug, Clone, PartialEq)] pub struct V2DatasetStatsResult { pub dataset_id: Uuid, pub handle_memory_id: Uuid, pub stats: BTreeMap<String, V2DatasetColumnStats> }
