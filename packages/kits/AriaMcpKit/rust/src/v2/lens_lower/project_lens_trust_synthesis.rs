//! `project_lens_trust_synthesis`: the `LensTrustSynthesis` lower receipt as its v2 wire data.

use serde_json::json;

use crate::v2::recall_lens::V2RecallLensResult;

use super::{json_value, one_row, required_field};

pub(super) fn project_lens_trust_synthesis(result: &V2RecallLensResult) -> Result<serde_json::Value, ()> {
    let row = one_row(result)?;
    let ranked_ids_raw = json_value(required_field(row, "ranked_ids")?)?;
    // Map each ranked-id object from internal snake_case to camelCase wire keys.
    // Gated rows carry only {id}; admissible rows carry {id, subject, bestSpan, eventTime}.
    let ranked_ids: Vec<serde_json::Value> = ranked_ids_raw
        .as_array()
        .ok_or(())?
        .iter()
        .map(|item| {
            let obj = item.as_object().ok_or(())?;
            let id = obj.get("id").and_then(|id| id.as_str()).ok_or(())?;
            let mut mapped = serde_json::Map::new();
            mapped.insert("id".to_owned(), json!(id.to_lowercase()));
            if let Some(s) = obj.get("subject") {
                mapped.insert("subject".to_owned(), s.clone());
            }
            if let Some(s) = obj.get("best_span") {
                mapped.insert("bestSpan".to_owned(), s.clone());
            }
            if let Some(s) = obj.get("event_time") {
                mapped.insert("eventTime".to_owned(), s.clone());
            }
            Ok(serde_json::Value::Object(mapped))
        })
        .collect::<Result<Vec<_>, ()>>()?;
    Ok(json!({
        "context": json_value(required_field(row, "context")?)?,
        "rankedIDs": ranked_ids,
        "highTrustCount": json_value(required_field(row, "high_trust_count")?)?,
    }))
}
