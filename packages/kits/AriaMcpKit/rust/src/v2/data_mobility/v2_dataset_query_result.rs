//! `V2DatasetQueryResult`: the rows a dataset query returns.

use std::collections::BTreeMap;

use uuid::Uuid;

use serving_lib::JsonValue;

#[derive(Debug, Clone, PartialEq)] pub struct V2DatasetQueryResult { pub dataset_id: Uuid, pub handle_memory_id: Uuid, pub state: String, pub sensitivity: String, pub rows_returned: u64, pub limit: u64, pub rows: Vec<BTreeMap<String, JsonValue>>, pub columns: Option<Vec<String>>, pub handle_row_count: Option<u64> }
