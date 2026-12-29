//! `sort_keys`, the recursive JSON object-key sort behind the canonical form.

/// Sort all JSON object keys recursively, producing a new Value where every
/// object's keys appear in ascending lexicographic order.
///
/// Required because `serde_json`'s `Value` map may be `IndexMap`-backed when
/// the `preserve_order` feature is active via Cargo feature unification (e.g.
/// GeniusLocusKit enables it, and feature unification propagates the flag to
/// every crate in the workspace). With `preserve_order` active, `to_value`
/// preserves struct declaration order rather than sorting — making the
/// two-step `to_value → to_string` pattern emit unsorted keys. This helper
/// restores the invariant explicitly, independent of serde_json's internal
/// map type, so canonical output is deterministic regardless of which crates
/// happen to be linked.
pub(crate) fn sort_keys(v: serde_json::Value) -> serde_json::Value {
    match v {
        serde_json::Value::Object(map) => {
            let mut pairs: Vec<(String, serde_json::Value)> =
                map.into_iter().map(|(k, v)| (k, sort_keys(v))).collect();
            pairs.sort_by(|a, b| a.0.cmp(&b.0));
            serde_json::Value::Object(pairs.into_iter().collect())
        }
        serde_json::Value::Array(arr) => {
            serde_json::Value::Array(arr.into_iter().map(sort_keys).collect())
        }
        other => other,
    }
}
