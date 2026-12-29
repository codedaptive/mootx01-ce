//! `project_lens_free_association`: the `LensFreeAssociation` lower receipt as its v2 wire data.

use serde_json::json;

use crate::v2::recall_lens::V2RecallLensResult;

use super::{json_value, required_field};

pub(super) fn project_lens_free_association(result: &V2RecallLensResult) -> Result<serde_json::Value, ()> {
    Ok(json!({
        "associations": result.rows.iter().map(|row| {
            let mut obj = serde_json::Map::new();
            let id = json_value(required_field(row, "memory_id")?)?;
            obj.insert("drawerID".to_owned(), json!(id.as_str().ok_or(())?.to_lowercase()));
            obj.insert("activation".to_owned(), json_value(required_field(row, "activation")?)?);
            if let Some(v) = row.get("event_time") { obj.insert("eventTime".to_owned(), json_value(v)?); }
            Ok(serde_json::Value::Object(obj))
        }).collect::<Result<Vec<_>, ()>>()?,
    }))
}
