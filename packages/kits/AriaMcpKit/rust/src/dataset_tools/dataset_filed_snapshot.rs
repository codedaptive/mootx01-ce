//! `DatasetFiledSnapshot`: the receipt of a filed dataset.

use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatasetFiledSnapshot {
    pub dataset_id: Uuid,
    pub handle_memory_id: String,
    pub name: String,
    pub location: String,
    pub wing: Option<String>,
    pub columns: usize,
    pub rows: usize,
    pub source: String,
    pub sensitivity: String,
    pub signatures: String,
}
