//! `DatasetQuerySnapshot`: the rows and handle facts of one dataset query.

use std::collections::BTreeMap;

use uuid::Uuid;

use serving_lib::JsonValue;

#[derive(Debug, Clone, PartialEq)]
pub struct DatasetQuerySnapshot {
    pub dataset_id: Uuid,
    pub handle_memory_id: String,
    pub state: String,
    pub sensitivity: String,
    pub rows_returned: usize,
    pub limit: usize,
    pub rows: Vec<BTreeMap<String, JsonValue>>,
    pub columns: Option<Vec<String>>,
    pub handle_row_count: Option<i64>,
}
