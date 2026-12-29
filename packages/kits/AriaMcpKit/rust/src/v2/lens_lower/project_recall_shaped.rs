//! `project_recall_shaped`: the `RecallShaped` lower receipt as its v2 wire data.

use serde_json::json;

use crate::v2::recall_lens::V2RecallLensResult;

use super::{json_value, one_row, required_field};

pub(super) fn project_recall_shaped(result: &V2RecallLensResult) -> Result<serde_json::Value, ()> {
    let row = one_row(result)?;
    Ok(json!({
        "resultKind": json_value(required_field(row, "resultKind")?)?,
        "items": json_value(required_field(row, "items")?)?,
        "readReceipt": json_value(required_field(row, "readReceipt")?)?,
    }))
}
