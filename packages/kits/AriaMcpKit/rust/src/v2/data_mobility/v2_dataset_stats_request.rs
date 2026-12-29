//! `V2DatasetStatsRequest`: the `moot_dataset_stats` arguments.

use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2DatasetStatsRequest { pub dataset_id: Uuid, pub column: Option<String>, pub estate_id: Option<Uuid> }
