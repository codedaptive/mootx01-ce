//! `project_lens_node_motion`: the `LensNodeMotion` lower receipt as its v2 wire data.

use serving_lib::JsonValue;
use crate::v2::recall_lens::V2RecallLensResult;

use super::{json_value, one_row, required_field};

pub(super) fn project_lens_node_motion(result: &V2RecallLensResult) -> Result<serde_json::Value, ()> {
    let row = one_row(result)?;
    let mut data = serde_json::Map::new();
    data.insert(
        "rowID".to_owned(),
        json_value(required_field(row, "row_id")?)?,
    );
    data.insert(
        "volatility".to_owned(),
        json_value(required_field(row, "volatility")?)?,
    );
    data.insert(
        "eventCount".to_owned(),
        json_value(required_field(row, "event_count")?)?,
    );
    data.insert(
        "anchorTrajectory".to_owned(),
        json_value(required_field(row, "anchor_trajectory")?)?,
    );
    data.insert(
        "reanchored".to_owned(),
        json_value(required_field(row, "reanchored")?)?,
    );
    data.insert(
        "anomaly".to_owned(),
        json_value(required_field(row, "anomaly")?)?,
    );
    for (source, target) in [
        ("last_event_physical_ms", "lastEventPhysicalMs"),
        ("current_anchor", "currentAnchor"),
    ] {
        let value = required_field(row, source)?;
        if !matches!(value, JsonValue::Null) {
            data.insert(target.to_owned(), json_value(value)?);
        }
    }
    Ok(serde_json::Value::Object(data))
}
