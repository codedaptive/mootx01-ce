//! `project_lens_concepts`: the `LensConcepts` lower receipt as its v2 wire data.

use serde_json::json;

use serving_lib::JsonValue;
use crate::v2::recall_lens::V2RecallLensResult;

use super::{json_value, one_row, required_field};

pub(super) fn project_lens_concepts(result: &V2RecallLensResult) -> Result<serde_json::Value, ()> {
    let row = one_row(result)?;
    let JsonValue::Array(concept_rows) = required_field(row, "concepts")? else {
        return Err(());
    };
    let concepts = concept_rows
        .iter()
        .map(|concept| {
            let JsonValue::Object(concept) = concept else {
                return Err(());
            };
            let mut output = serde_json::Map::new();
            output.insert(
                "intent".to_owned(),
                json_value(required_field(concept, "intent")?)?,
            );
            output.insert(
                "extentDrawerIDs".to_owned(),
                json_value(required_field(concept, "extentDrawerIDs")?)?,
            );
            output.insert(
                "support".to_owned(),
                json_value(required_field(concept, "support")?)?,
            );
            let stability = required_field(concept, "stability")?;
            if !matches!(stability, JsonValue::Null) {
                output.insert("stability".to_owned(), json_value(stability)?);
            }
            Ok(serde_json::Value::Object(output))
        })
        .collect::<Result<Vec<_>, ()>>()?;
    Ok(json!({
        "concepts": concepts,
        "drawerCount": json_value(required_field(row, "drawer_count")?)?,
        "coverDeltas": json_value(required_field(row, "cover_deltas")?)?,
        "implications": json_value(required_field(row, "implications")?)?,
        "implicationsTruncated": json_value(required_field(row, "implications_truncated")?)?,
    }))
}
