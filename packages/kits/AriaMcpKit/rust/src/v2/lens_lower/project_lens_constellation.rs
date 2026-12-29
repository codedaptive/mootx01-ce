//! `project_lens_constellation`: the `LensConstellation` lower receipt as its v2 wire data.

use serde_json::json;

use crate::v2::recall_lens::V2RecallLensResult;

use super::{json_value, required_field};

pub(super) fn project_lens_constellation(result: &V2RecallLensResult) -> Result<serde_json::Value, ()> {
    Ok(json!({
        "communities": result.rows.iter().map(|row| {
            let ids = json_value(required_field(row, "memory_ids")?)?;
            ids.as_array().ok_or(())?.iter()
                .map(|id| Ok(json!(id.as_str().ok_or(())?.to_lowercase())))
                .collect::<Result<Vec<_>, ()>>()
        }).collect::<Result<Vec<_>, ()>>()?,
    }))
}
