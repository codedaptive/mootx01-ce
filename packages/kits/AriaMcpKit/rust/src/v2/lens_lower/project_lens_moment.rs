//! `project_lens_moment`: the `LensMoment` lower receipt as its v2 wire data.

use serde_json::json;

use crate::v2::recall_lens::V2RecallLensResult;

use super::{json_value, one_row, required_field};

pub(super) fn project_lens_moment(result: &V2RecallLensResult) -> Result<serde_json::Value, ()> {
    let row = one_row(result)?;
    Ok(json!({
        "windowCount": json_value(required_field(row, "window_count")?)?,
        "ranking": json_value(required_field(row, "ranking")?)?,
    }))
}
