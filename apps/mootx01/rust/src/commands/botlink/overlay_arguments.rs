use serde_json::Value;

/// Overlay KV pairs onto a `--args` base object. KV wins on key collision
/// (`--args` is the base, `--key value` is the override).
pub(super) fn overlay_arguments(base: Value, overlay: Value) -> Value {
    let mut merged = match base {
        Value::Object(m) => m,
        _ => serde_json::Map::new(),
    };
    if let Value::Object(kv) = overlay {
        for (k, v) in kv {
            merged.insert(k, v);
        }
    }
    Value::Object(merged)
}
