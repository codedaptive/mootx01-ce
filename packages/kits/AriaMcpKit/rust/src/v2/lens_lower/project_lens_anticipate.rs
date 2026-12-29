//! `project_lens_anticipate`: the `LensAnticipate` lower receipt as its v2 wire data.

use serde_json::json;

use crate::v2::recall_lens::V2RecallLensResult;

use super::{json_value, required_field};

pub(super) fn project_lens_anticipate(result: &V2RecallLensResult) -> Result<serde_json::Value, ()> {
    Ok(json!({
        "actions": result.rows.iter().map(|row| Ok(json!({
            "action": json_value(required_field(row, "action")?)?,
            "successRate": json_value(required_field(row, "success_rate")?)?,
            "count": json_value(required_field(row, "count")?)?,
        }))).collect::<Result<Vec<_>, ()>>()?,
    }))
}
