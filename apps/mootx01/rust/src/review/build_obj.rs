//! `build_obj`: a JSON object with sorted keys.

use std::collections::BTreeMap;

/// Build a JSON object Value with BTreeMap-backed sorted keys.
///
/// The N in the type parameter is inferred as the array size; all call sites
/// pass a fixed-size array literal so this is zero-overhead.
pub(super) fn build_obj<const N: usize>(
    fields: [(&str, serde_json::Value); N],
) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    // Insert all fields; serde_json::Map preserves insertion order but we
    // need sorted-key output. We build a BTreeMap first, then convert.
    let mut btree: BTreeMap<&str, serde_json::Value> = BTreeMap::new();
    for (k, v) in fields {
        btree.insert(k, v);
    }
    for (k, v) in btree {
        map.insert(k.to_string(), v);
    }
    serde_json::Value::Object(map)
}
