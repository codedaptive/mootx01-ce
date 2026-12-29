//! Adds `meta.withheldBySensitivity` to a successful result when the call
//! asked for it and a count was recorded.
use super::call_state::CALL;

pub(crate) fn egress(mut result: serde_json::Value) -> serde_json::Value {
    let count = CALL.with(|s| { let s = s.borrow(); if s.enabled { s.count } else { None } });
    if result["isError"] != true {
        if let (Some(count), Some(meta)) = (count, result["structuredContent"]["meta"].as_object_mut()) {
            meta.insert("withheldBySensitivity".into(), serde_json::json!(count));
        }
    }
    result
}
