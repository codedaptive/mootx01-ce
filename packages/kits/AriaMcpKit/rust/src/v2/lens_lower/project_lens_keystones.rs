//! `project_lens_keystones`: the `LensKeystones` lower receipt as its v2 wire data.

use serde_json::json;

use crate::v2::recall_lens::V2RecallLensResult;

use super::{json_value, required_field};

// Stored spellings are retained through lookup and recipe execution;
// these lens identifiers are lowercased only at the wire, as in Swift.
pub(super) fn project_lens_keystones(result: &V2RecallLensResult) -> Result<serde_json::Value, ()> {
    Ok(json!({
        "keystones": result.rows.iter().map(|row| {
            let id = json_value(required_field(row, "memory_id")?)?;
            let centrality = json_value(required_field(row, "centrality")?)?;
            let mut obj = serde_json::Map::new();
            obj.insert("id".to_owned(), json!(id.as_str().ok_or(())?.to_lowercase()));
            obj.insert("centrality".to_owned(), centrality);
            // Dense fields: present only for admissible (non-gated) rows.
            if let Some(v) = row.get("subject") {
                obj.insert("subject".to_owned(), json_value(v)?);
            }
            if let Some(v) = row.get("best_span") {
                obj.insert("bestSpan".to_owned(), json_value(v)?);
            }
            if let Some(v) = row.get("event_time") {
                obj.insert("eventTime".to_owned(), json_value(v)?);
            }
            Ok(serde_json::Value::Object(obj))
        }).collect::<Result<Vec<_>, ()>>()?,
    }))
}
