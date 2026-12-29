//! `project_lens_cohesion`: the `LensCohesion` lower receipt as its v2 wire data.

use serde_json::json;

use crate::v2::recall_lens::V2RecallLensResult;

use super::{json_value, one_row, required_field};

pub(super) fn project_lens_cohesion(result: &V2RecallLensResult) -> Result<serde_json::Value, ()> {
    let row = one_row(result)?;
    Ok(json!({
        "considered": json_value(required_field(row, "considered")?)?,
        "outliers": json_value(required_field(row, "outlier_memory_ids")?)?,
    }))
}
