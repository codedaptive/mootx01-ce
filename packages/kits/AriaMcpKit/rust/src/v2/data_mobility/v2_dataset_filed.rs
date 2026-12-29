//! `V2DatasetFiled`: the receipt of a filed dataset.

use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)] pub struct V2DatasetFiled { pub dataset_id: Uuid, pub handle_memory_id: Uuid, pub name: String, pub location: String, pub wing: Option<String>, pub columns: u64, pub rows: u64, pub source: String, pub sensitivity: String, pub signatures: String }
