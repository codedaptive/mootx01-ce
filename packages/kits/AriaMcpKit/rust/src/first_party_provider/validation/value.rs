//! The checks of one value against its declared property: type, enum,
//! constant, bounds and UUID format.

use serde_json::{Map, Value};
use unicode_segmentation::UnicodeSegmentation;

use crate::v2::codec::{decode_uuid, invalid_scalar, V2DecodeResult, V2InvalidArgument};

pub(super) fn check_value(value: &Value, property: &Map<String, Value>, key: &str) -> V2DecodeResult<()> {
    let wrong_type = match property.get("type").and_then(Value::as_str) {
        Some("string") => !value.is_string(),
        Some("integer") => value.as_i64().is_none(),
        Some("boolean") => !value.is_boolean(),
        _ => false,
    };
    if wrong_type {
        return Err(invalid_scalar(key, property["type"].as_str().unwrap_or_default()));
    }
    if let Some(members) = property.get("enum").and_then(Value::as_array) {
        if !members.contains(value) {
            let allowed: Vec<String> = members.iter().filter_map(Value::as_str).map(str::to_owned).collect();
            let error = V2InvalidArgument::new(key, format!("Argument '{key}' is not one of the declared values."));
            return Err(if allowed.is_empty() { error } else { error.allowed(allowed) });
        }
    }
    if property.get("const").is_some_and(|constant| constant != value) {
        return Err(V2InvalidArgument::new(key, format!("Argument '{key}' must equal its declared constant."))
            .correction(format!("Provide '{key}' equal to its declared constant value.")));
    }
    check_bounds(value, property, key)?;
    let malformed_uuid = property.get("format").and_then(Value::as_str) == Some("uuid")
        && value.as_str().is_some_and(|text| decode_uuid(text, key).is_err());
    if malformed_uuid {
        return Err(V2InvalidArgument::new(key, format!("Argument '{key}' must be a UUID string."))
            .correction("Provide a valid UUID; accepted input casing is normalized on output."));
    }
    Ok(())
}

/// `minimum`, `minLength` and `maxLength`. Lengths count grapheme clusters,
/// as Swift's `String.count` does.
fn check_bounds(value: &Value, property: &Map<String, Value>, key: &str) -> V2DecodeResult<()> {
    let bound = |name: &str| property.get(name).and_then(Value::as_i64);
    if let (Some(minimum), Some(integer)) = (bound("minimum"), value.as_i64()) {
        if integer < minimum {
            return Err(V2InvalidArgument::new(key, format!("Argument '{key}' is below its declared minimum."))
                .correction(format!("Argument '{key}' must be at least {minimum}.")));
        }
    }
    let Some(length) = value.as_str().map(|text| i64::try_from(text.graphemes(true).count()).unwrap_or(i64::MAX)) else {
        return Ok(());
    };
    if let Some(minimum) = bound("minLength").filter(|minimum| length < *minimum) {
        return Err(V2InvalidArgument::new(key, format!("Argument '{key}' is shorter than its declared minimum."))
            .correction(format!("Argument '{key}' must be at least {minimum} {}.", characters(minimum))));
    }
    if let Some(maximum) = bound("maxLength").filter(|maximum| length > *maximum) {
        return Err(V2InvalidArgument::new(key, format!("Argument '{key}' is longer than its declared maximum."))
            .correction(format!("Argument '{key}' must be at most {maximum} {}.", characters(maximum))));
    }
    Ok(())
}

fn characters(count: i64) -> &'static str {
    if count == 1 { "character" } else { "characters" }
}
