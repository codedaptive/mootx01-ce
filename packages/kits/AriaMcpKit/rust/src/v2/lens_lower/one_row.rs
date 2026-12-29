//! The single row of a one-row lens result.

use std::collections::BTreeMap;

use serving_lib::JsonValue;
use crate::v2::recall_lens::V2RecallLensResult;

pub(super) fn one_row(result: &V2RecallLensResult) -> Result<&BTreeMap<String, JsonValue>, ()> {
    result
        .rows
        .first()
        .filter(|_| result.rows.len() == 1)
        .ok_or(())
}
