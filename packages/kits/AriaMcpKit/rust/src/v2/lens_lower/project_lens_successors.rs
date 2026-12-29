//! `project_lens_successors`: the `LensSuccessors` lower receipt as its v2 wire data.

use serde_json::json;

use crate::v2::recall_lens::V2RecallLensResult;

use super::{json_value, required_field};

pub(super) fn project_lens_successors(result: &V2RecallLensResult) -> Result<serde_json::Value, ()> {
    Ok(json!({
        "successors": result.rows.iter().map(|row| {
            let mut obj = serde_json::Map::new();
            let id = json_value(required_field(row, "id")?)?;
            obj.insert("id".to_owned(), json!(id.as_str().ok_or(())?.to_lowercase()));
            obj.insert("weight".to_owned(), json_value(required_field(row, "weight")?)?);
            if let Some(v) = row.get("event_time") { obj.insert("eventTime".to_owned(), json_value(v)?); }
            Ok(serde_json::Value::Object(obj))
        }).collect::<Result<Vec<_>, ()>>()?,
    }))
}
