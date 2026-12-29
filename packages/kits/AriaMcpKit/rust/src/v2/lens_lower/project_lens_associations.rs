//! `project_lens_associations`: the `LensAssociations` lower receipt as its v2 wire data.

use serde_json::json;

use crate::v2::recall_lens::V2RecallLensResult;

use super::{json_value, one_row, required_field};

pub(super) fn project_lens_associations(result: &V2RecallLensResult) -> Result<serde_json::Value, ()> {
    let row = one_row(result)?;
    Ok(json!({
        "rules": json_value(required_field(row, "rules")?)?,
        "drawerCount": json_value(required_field(row, "drawer_count")?)?,
        "labelOverflow": json_value(required_field(row, "label_overflow")?)?,
    }))
}
