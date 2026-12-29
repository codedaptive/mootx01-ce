use std::collections::BTreeMap;

use serving_lib::JsonValue;

use super::V2RecallLensOperation;

/// Deliberately compact typed output envelope.  The lower adapter must return
/// operation-owned rows; it cannot submit a rendered blob for reparsing.
#[derive(Debug, Clone, PartialEq)]
pub struct V2RecallLensResult {
    pub operation: V2RecallLensOperation,
    pub rows: Vec<BTreeMap<String, JsonValue>>,
}
