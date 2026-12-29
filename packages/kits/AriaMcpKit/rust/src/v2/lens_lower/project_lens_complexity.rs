//! `project_lens_complexity`: the `LensComplexity` lower receipt as its v2 wire data.

use serde_json::json;

use serving_lib::JsonValue;
use crate::v2::recall_lens::V2RecallLensResult;

use super::{json_value, one_row, required_field};

pub(super) fn project_lens_complexity(result: &V2RecallLensResult) -> Result<serde_json::Value, ()> {
    let row = one_row(result)?;
    let result_value = required_field(row, "result")?;
    let JsonValue::Object(result_row) = result_value else {
        return Err(());
    };
    let mut metrics = serde_json::Map::new();
    metrics.insert(
        "entropyA".to_owned(),
        json_value(required_field(result_row, "entropyA")?)?,
    );
    for (source, target) in [
        ("entropyB", "entropyB"),
        ("mutualInformation", "mutualInformation"),
    ] {
        let value = required_field(result_row, source)?;
        if !matches!(value, JsonValue::Null) {
            metrics.insert(target.to_owned(), json_value(value)?);
        }
    }
    Ok(json!({
        "totalCount": json_value(required_field(row, "total_count")?)?,
        "result": serde_json::Value::Object(metrics),
    }))
}
