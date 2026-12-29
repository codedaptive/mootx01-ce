//! `sorted_json_text`: the text frame Swift's `JSONSerialization` writes.

use serde_json::Value;

/// The text Swift's `JSONSerialization` writes with `.sortedKeys`: compact,
/// object keys sorted by byte order at every depth, non-ASCII left raw and
/// every `/` in a string escaped as `\/`. Keys are sorted here rather than
/// trusting `Map`'s order, because `preserve_order` keeps insertion order.
pub fn sorted_json_text(value: &Value) -> String {
    let mut out = String::new();
    write_sorted(value, &mut out);
    out
}

fn write_sorted(value: &Value, out: &mut String) {
    match value {
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            out.push('{');
            for (index, key) in keys.into_iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                write_string(key, out);
                out.push(':');
                write_sorted(&map[key], out);
            }
            out.push('}');
        }
        Value::Array(items) => {
            out.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                write_sorted(item, out);
            }
            out.push(']');
        }
        Value::String(text) => write_string(text, out),
        scalar => out.push_str(&scalar.to_string()),
    }
}

// serde's string escaping never emits `/` inside an escape sequence, so every
// `/` in its output is a literal slash.
fn write_string(text: &str, out: &mut String) {
    out.push_str(&Value::from(text).to_string().replace('/', "\\/"));
}

#[cfg(test)] #[path = "sorted_json_text_tests.rs"] mod tests;
