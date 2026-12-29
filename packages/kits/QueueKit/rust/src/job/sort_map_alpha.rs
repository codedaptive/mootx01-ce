// sort_map_alpha: a JSON value with every object's keys sorted (SPEC C-7).

use serde_json::{Map, Value};

/// Recursively sort all object keys alphabetically.
pub(super) fn sort_map_alpha(v: Value) -> Value {
    match v {
        Value::Object(m) => {
            let mut entries: Vec<(String, Value)> = m.into_iter()
                .map(|(k, v)| (k, sort_map_alpha(v))).collect();
            entries.sort_by(|a, b| a.0.cmp(&b.0));
            let mut out = Map::new();
            for (k, v) in entries { out.insert(k, v); }
            Value::Object(out)
        }
        Value::Array(arr) => Value::Array(
            arr.into_iter().map(sort_map_alpha).collect()),
        other => other,
    }
}
