//! `normalize_json`: a JSON value with sorted-key objects at every level.

use std::collections::BTreeMap;

/// Normalize a JSON Value to use BTreeMap-backed objects at every level,
/// producing sorted-key output when serialized. Used to canonicalize
/// the expectedSession from the vector file before comparison.
pub fn normalize_json(v: serde_json::Value) -> serde_json::Value {
    match v {
        serde_json::Value::Object(map) => {
            let mut btree: BTreeMap<String, serde_json::Value> = BTreeMap::new();
            for (k, val) in map {
                btree.insert(k, normalize_json(val));
            }
            let mut out = serde_json::Map::new();
            for (k, val) in btree {
                out.insert(k, val);
            }
            serde_json::Value::Object(out)
        }
        serde_json::Value::Array(arr) => {
            serde_json::Value::Array(arr.into_iter().map(normalize_json).collect())
        }
        other => other,
    }
}
