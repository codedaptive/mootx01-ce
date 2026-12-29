use serde_json::Value;

/// Serialize a JSON value for stdout: one line, sorted keys (byte order),
/// slashes unescaped (serde_json never escapes slashes by default).
///
/// serde_json is compiled with the `preserve_order` feature (unified via
/// genius-locus-kit/queuekit), so `to_string()` emits keys in insertion order,
/// NOT sorted. Swift serializes with `.sortedKeys`, so explicit recursive
/// sorting is MANDATORY here for byte parity with the Swift port. Every stdout
/// value goes through this function.
pub fn serialize_stdout(value: &Value) -> String {
    sort_keys_recursive(value).to_string()
}

fn sort_keys_recursive(value: &Value) -> Value {
    match value {
        Value::Object(map) => {
            // Collect and sort keys by byte order (ASCII keys throughout botLink
            // output). Rebuild the object with keys in sorted order so that
            // preserve_order retains the correct sequence on serialization.
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            let mut sorted = serde_json::Map::new();
            for k in keys {
                sorted.insert(k.clone(), sort_keys_recursive(&map[k]));
            }
            Value::Object(sorted)
        }
        Value::Array(arr) => Value::Array(arr.iter().map(sort_keys_recursive).collect()),
        other => other.clone(),
    }
}
