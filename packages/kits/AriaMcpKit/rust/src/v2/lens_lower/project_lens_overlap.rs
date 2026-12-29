//! `project_lens_overlap`: the `LensOverlap` lower receipt as its v2 wire data.

use serde_json::json;

use crate::v2::recall_lens::V2RecallLensResult;

use super::{json_value, one_row, required_field};

pub(super) fn project_lens_overlap(result: &V2RecallLensResult) -> Result<serde_json::Value, ()> {
    let row = one_row(result)?;
    Ok(json!({
        "overlap": json_value(required_field(row, "overlap")?)?,
        "aSufficient": json_value(required_field(row, "a_sufficient")?)?,
        "bSufficient": json_value(required_field(row, "b_sufficient")?)?,
    }))
}
