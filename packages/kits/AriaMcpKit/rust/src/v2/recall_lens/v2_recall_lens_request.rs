//! A decoded recall-lens call: its operation, estate and typed arguments.
use std::collections::BTreeMap;

use uuid::Uuid;

use super::{V2RecallLensOperation, V2RecallLensValue};

#[derive(Debug, Clone, PartialEq)]
pub struct V2RecallLensRequest {
    pub operation: V2RecallLensOperation,
    pub estate_id: Option<Uuid>,
    pub values: BTreeMap<String, V2RecallLensValue>,
}
