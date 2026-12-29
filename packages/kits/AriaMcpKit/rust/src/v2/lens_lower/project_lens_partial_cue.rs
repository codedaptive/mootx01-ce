//! `project_lens_partial_cue`: the `LensPartialCue` lower receipt as its v2 wire data.

use serde_json::json;

use crate::v2::recall_lens::V2RecallLensResult;

use super::{json_value, required_field};

pub(super) fn project_lens_partial_cue(result: &V2RecallLensResult) -> Result<serde_json::Value, ()> {
    // Map internal snake_case row fields to camelCase wire keys.
    // Dense fields (subject, bestSpan, sscFacts, room) are conditionally projected.
    // Only admissible rows may carry bestSpan, sscFacts, or room; restricted/secret
    // rows may carry a redaction-marker subject.
    let items: Result<Vec<serde_json::Value>, ()> = result.rows.iter().map(|row| {
        let mut obj = serde_json::Map::new();
        obj.insert("id".to_owned(), json_value(required_field(row, "memory_id")?)?);
        if let Some(v) = row.get("subject") {
            obj.insert("subject".to_owned(), json_value(v)?);
        }
        if let Some(v) = row.get("best_span") {
            obj.insert("bestSpan".to_owned(), json_value(v)?);
        }
        if let Some(v) = row.get("ssc_facts") {
            obj.insert("sscFacts".to_owned(), json_value(v)?);
        }
        obj.insert("eventTime".to_owned(), json_value(required_field(row, "event_time")?)?);
        obj.insert("score".to_owned(), json_value(required_field(row, "score")?)?);
        if let Some(v) = row.get("room") {
            obj.insert("room".to_owned(), json_value(v)?);
        }
        Ok(serde_json::Value::Object(obj))
    }).collect();
    Ok(json!({ "results": items? }))
}
