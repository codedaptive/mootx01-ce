//! The exact bytes Swift's `JSONEncoder` writes with `.sortedKeys` and
//! `.withoutEscapingSlashes`, the encoder Swift `FactCanonicalValueStore`
//! uses for `kg_fact_canonical_values.canonical_payload`. The shared vector
//! `Tests/Conformance/canonical_payload_v1.json` pins the result in both ports.
//!
//! serde_json alone does not produce these bytes:
//! - Key order. serde_json writes struct fields in declaration order, and when
//!   Cargo feature unification turns on `preserve_order` (GeniusLocusKit asks for
//!   it) a `Value` map keeps insertion order too. Every object is sorted here,
//!   recursively, whatever map type backs `Value`.
//! - Doubles. serde_json writes `1.0` and `0.00001`; Swift writes the shortest
//!   round-trip digits with `.0` dropped (`1`) and switches to exponent form,
//!   with a signed exponent of at least two digits, below 1e-4 or above 2^53
//!   (`1e-05`, `1e+16`). The vector's `doubleText` table pins both ends.
//!
//! Strings and integers serialize identically in both encoders: the same
//! short escapes for `"`, `\`, `\n`, `\r`, `\t`, `\u{8}` and `\u{c}`, other
//! control characters as lowercase `\u00xx`, `/` and non-ASCII text left raw.
use serde_json::Value;

/// Swift `JSONEncoder` bytes of `value`: compact, keys sorted, slashes raw.
/// `None` when the value holds a non-finite double, which Swift refuses to encode.
pub(crate) fn swift_json_bytes(value: &Value) -> Option<Vec<u8>> {
    let mut out = String::new();
    write(value, &mut out)?;
    Some(out.into_bytes())
}

fn write(value: &Value, out: &mut String) -> Option<()> {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(flag) => out.push_str(if *flag { "true" } else { "false" }),
        Value::Number(number) => {
            if number.is_i64() || number.is_u64() {
                out.push_str(&number.to_string());
            } else {
                out.push_str(&swift_double(number.as_f64()?)?);
            }
        }
        Value::String(text) => out.push_str(&serde_json::to_string(text).ok()?),
        Value::Array(items) => {
            out.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 { out.push(','); }
                write(item, out)?;
            }
            out.push(']');
        }
        Value::Object(map) => {
            // Swift's `.sortedKeys` orders keys by their UTF-8 bytes, which is
            // Rust's `str` ordering.
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            out.push('{');
            for (index, key) in keys.into_iter().enumerate() {
                if index > 0 { out.push(','); }
                out.push_str(&serde_json::to_string(key).ok()?);
                out.push(':');
                write(&map[key], out)?;
            }
            out.push('}');
        }
    }
    Some(())
}

/// What Swift's `JSONEncoder` writes for a `Double`: the shortest round-trip
/// digits, no trailing `.0`.
fn swift_double(value: f64) -> Option<String> {
    if !value.is_finite() { return None; }
    if value == 0.0 { return Some(if value.is_sign_negative() { "-0" } else { "0" }.into()); }
    // `{:e}` gives the shortest round-trip digits: "d.ddde<exp>".
    let scientific = format!("{:e}", value.abs());
    let (mantissa, exponent) = scientific.split_once('e')?;
    let exponent: i32 = exponent.parse().ok()?;
    let digits: String = mantissa.chars().filter(|c| *c != '.').collect();
    let sign = if value < 0.0 { "-" } else { "" };
    // JSONEncoder prints positionally from 1e-4 through 2^53 and in exponent
    // form outside that range; the vector's doubleText rows pin both ends.
    let text = if !(1e-4..=9_007_199_254_740_992.0).contains(&value.abs()) {
        let mantissa = if digits.len() == 1 { digits.clone() } else { format!("{}.{}", &digits[..1], &digits[1..]) };
        format!("{mantissa}e{}{:02}", if exponent < 0 { '-' } else { '+' }, exponent.abs())
    } else if exponent < 0 {
        format!("0.{}{digits}", "0".repeat((-exponent - 1) as usize))
    } else {
        let point = exponent as usize + 1;
        if digits.len() <= point {
            format!("{digits}{}", "0".repeat(point - digits.len()))
        } else {
            format!("{}.{}", &digits[..point], &digits[point..])
        }
    };
    Some(format!("{sign}{text}"))
}

#[cfg(test)]
mod tests {
    use super::swift_double;

    /// The vector's `doubleText` table, which the Swift conformance test
    /// checks against `JSONEncoder` itself.
    #[test]
    fn doubles_print_as_swift_json_encoder_prints_them() {
        let vector: serde_json::Value = serde_json::from_str(include_str!("../../Tests/Conformance/canonical_payload_v1.json")).unwrap();
        let table = vector["doubleText"].as_array().expect("doubleText");
        assert!(table.len() >= 10);
        for row in table {
            let literal = row["literal"].as_str().unwrap();
            let value: f64 = literal.parse().unwrap();
            assert_eq!(swift_double(value).as_deref(), row["swift"].as_str(), "{literal}");
        }
        assert_eq!(swift_double(f64::NAN), None);
        assert_eq!(swift_double(f64::INFINITY), None);
    }
}
