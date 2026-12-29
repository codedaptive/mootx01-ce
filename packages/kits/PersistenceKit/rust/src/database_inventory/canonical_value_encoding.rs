//! canonical_value_encoding: the cross-port-stable encoding of one TypedValue.

use crate::types::TypedValue;
use std::fmt::Write as _;

/// Canonical, cross-port-stable encoding of one TypedValue.
pub fn canonical_value_encoding(value: &TypedValue) -> String {
    match value {
        TypedValue::Null => "n".to_string(),
        TypedValue::Bool(b) => format!("b:{}", u8::from(*b)),
        TypedValue::Int(i) => format!("i:{i}"),
        TypedValue::Bitmap(i) => format!("m:{i}"),
        // IEEE-754 bit pattern — float TEXT rendering is not stable across
        // ports; the bit pattern is (f64 wire discipline).
        TypedValue::Float(d) => format!("f:{:016x}", d.to_bits()),
        TypedValue::Text(t) => format!("t:{}:{t}", t.len()),
        TypedValue::Blob(bytes) => {
            let mut s = format!("x:{}:", bytes.len());
            for b in bytes {
                let _ = write!(s, "{b:02x}");
            }
            s
        }
        TypedValue::Uuid(u) => format!("u:{u}"),
        // Epoch milliseconds. The other port rounds its Date to match.
        TypedValue::Timestamp(millis) => format!("s:{millis}"),
        TypedValue::Json(bytes) => match std::str::from_utf8(bytes) {
            Ok(text) => format!("j:{}:{text}", bytes.len()),
            Err(_) => {
                let mut s = format!("j:{}:", bytes.len());
                for b in bytes {
                    let _ = write!(s, "{b:02x}");
                }
                s
            }
        },
        TypedValue::Hlc(hlc) => format!("h:{}", hlc.packed()),
        // Four big-endian 64-bit blocks as 16-hex-digit groups — the block
        // layout both ports share (`Fingerprint256` blocks 0..3).
        TypedValue::Fingerprint(fp) => format!(
            "p:{:016x}{:016x}{:016x}{:016x}",
            fp.block(0),
            fp.block(1),
            fp.block(2),
            fp.block(3)
        ),
        TypedValue::Array(elements) => {
            let inner: Vec<String> = elements.iter().map(canonical_value_encoding).collect();
            format!("a:[{}]", inner.join(","))
        }
    }
}
