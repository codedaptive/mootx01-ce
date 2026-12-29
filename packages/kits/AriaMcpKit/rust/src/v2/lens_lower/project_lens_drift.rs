//! `project_lens_drift`: the `LensDrift` lower receipt as its v2 wire data.

use serde_json::json;

use crate::v2::recall_lens::V2RecallLensResult;

use super::{json_value, one_row, required_field};

pub(super) fn project_lens_drift(result: &V2RecallLensResult) -> Result<serde_json::Value, ()> {
    let row = one_row(result)?;
    Ok(json!({
        "beforeCount": json_value(required_field(row, "before_count")?)?,
        "afterCount": json_value(required_field(row, "after_count")?)?,
        "drift": json_value(required_field(row, "drift")?)?,
    }))
}
