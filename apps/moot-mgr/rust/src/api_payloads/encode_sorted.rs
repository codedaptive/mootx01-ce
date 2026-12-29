//! `encode_sorted`: compact JSON with sorted object keys, and its recursive writer.

use serde::Serialize;

// ───────────────────────── JSON encoding helper ─────────────────────────────

/// Encode a payload to compact JSON bytes with SORTED object keys (byte-stable,
/// testable, cache-friendly).
///
/// This re-serializes through a `serde_json::Value` and walks it, emitting object
/// keys in sorted order. serde_json's `Map` is BTreeMap-backed (sorted) by default.
/// The `preserve_order` feature switches it to IndexMap, which keeps insertion
/// order. This build graph enables `preserve_order` (see
/// `packages/kits/GeniusLocusKit/rust/Cargo.toml`), so the explicit walk is what
/// sorts the output here. Every timestamp field is already an ISO-8601 String, so
/// no date strategy is needed.
pub fn encode_sorted<T: Serialize>(value: &T) -> Result<Vec<u8>, serde_json::Error> {
    let v = serde_json::to_value(value)?;
    let mut out = Vec::new();
    write_sorted(&v, &mut out);
    Ok(out)
}

/// Recursively write a `serde_json::Value` as compact JSON with object keys in
/// sorted (lexicographic byte) order.
fn write_sorted(v: &serde_json::Value, out: &mut Vec<u8>) {
    match v {
        serde_json::Value::Object(map) => {
            out.push(b'{');
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            for (i, k) in keys.iter().enumerate() {
                if i > 0 {
                    out.push(b',');
                }
                // Keys go through the scalar path so quotes and control characters are escaped.
                let key_json = serde_json::Value::String((*k).clone());
                write_sorted(&key_json, out);
                out.push(b':');
                write_sorted(&map[*k], out);
            }
            out.push(b'}');
        }
        serde_json::Value::Array(arr) => {
            out.push(b'[');
            for (i, item) in arr.iter().enumerate() {
                if i > 0 {
                    out.push(b',');
                }
                write_sorted(item, out);
            }
            out.push(b']');
        }
        // Scalars: serde_json's own compact encoding is canonical.
        scalar => {
            let s = serde_json::to_vec(scalar).expect("scalar re-encode cannot fail");
            out.extend_from_slice(&s);
        }
    }
}
