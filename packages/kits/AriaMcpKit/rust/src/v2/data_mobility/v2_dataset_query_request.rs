//! `V2DatasetQueryRequest`: the `moot_dataset_query` arguments.

use std::collections::BTreeMap;

use uuid::Uuid;

use serving_lib::JsonValue;

#[derive(Debug, Clone, PartialEq)]
pub struct V2DatasetQueryRequest {
    pub dataset_id: Uuid,
    pub where_clause: Option<BTreeMap<String, JsonValue>>,
    pub order_by: Option<Vec<JsonValue>>,
    pub limit: Option<usize>,
    pub columns: Option<Vec<JsonValue>>,
    pub estate_id: Option<Uuid>,
}
