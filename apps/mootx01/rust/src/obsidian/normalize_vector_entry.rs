//! `normalize_vector_entry`: a vector entry with sorted keys and no `_comment`
//! (same pattern as review/normalize_json.rs).

use std::collections::BTreeMap;

/// Normalize a JSON Value to sorted-key objects at every level.
///
/// Strips the `_comment` key (used in vector files for human annotation;
/// never part of the canonical wire shape). Returns the cleaned,
/// sorted-key value for comparison against Rust-generated output.
pub fn normalize_vector_entry(v: serde_json::Value) -> serde_json::Value {
    match v {
        serde_json::Value::Object(map) => {
            let mut btree: BTreeMap<String, serde_json::Value> = BTreeMap::new();
            for (k, val) in map {
                // Drop _comment — it is a documentation field, not wire data.
                if k == "_comment" { continue; }
                btree.insert(k, normalize_vector_entry(val));
            }
            let mut out = serde_json::Map::new();
            for (k, val) in btree {
                out.insert(k, val);
            }
            serde_json::Value::Object(out)
        }
        serde_json::Value::Array(arr) => {
            serde_json::Value::Array(arr.into_iter().map(normalize_vector_entry).collect())
        }
        other => other,
    }
}
