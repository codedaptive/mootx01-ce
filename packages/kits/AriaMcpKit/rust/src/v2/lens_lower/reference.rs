//! The bias lens's typed `reference` distribution.

use serving_lib::JsonValue;
use crate::v2::recall_lens::{V2RecallLensRequest, V2RecallLensValue};

pub(super) fn reference(request: &V2RecallLensRequest) -> Result<Vec<(String, f64)>, ()> {
    let Some(value) = request.values.get("reference") else {
        return Ok(Vec::new());
    };
    let V2RecallLensValue::Array(entries) = value else {
        return Err(());
    };
    entries
        .iter()
        .map(|entry| {
            let JsonValue::Object(entry) = entry else {
                return Err(());
            };
            let Some(JsonValue::String(label)) = entry.get("label") else {
                return Err(());
            };
            let Some(mass) = entry.get("mass").and_then(JsonValue::as_f64) else {
                return Err(());
            };
            Ok((label.clone(), mass))
        })
        .collect()
}
