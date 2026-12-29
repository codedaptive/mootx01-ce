//! A lens result from its rows.

use std::collections::BTreeMap;

use serving_lib::JsonValue;
use crate::v2::recall_lens::{V2RecallLensOperation, V2RecallLensResult};

pub(super) fn result(
    operation: V2RecallLensOperation,
    rows: Vec<BTreeMap<String, JsonValue>>,
) -> V2RecallLensResult {
    V2RecallLensResult { operation, rows }
}
