// codechi:test rit
//! The fingerprint, array and JSON binds (PERSISTENCEKIT_SPEC B-21) against the shared fixture, without a server.

use super::*;
use postgres::types::{IsNull, Type};
use substrate_types::fingerprint256::Fingerprint256;

fn fixture_rows() -> Vec<(String, String, String, String)> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../Tests/Conformance/postgres_bind_values.tsv");
    std::fs::read_to_string(path)
        .expect("shared fixture")
        .split('\n')
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), 4, "fixture row has four fields: {l}");
            (f[0].to_string(), f[1].to_string(), f[2].to_string(), f[3].to_string())
        })
        .collect()
}

/// Decode the fixture's %XX escapes into UTF-8 text.
fn percent_decoded(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            out.push(u8::from_str_radix(&s[i + 1..i + 3], 16).expect("hex escape"));
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(out).expect("UTF-8")
}

fn hex_bytes(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).expect("hex")).collect()
}

fn fingerprint(s: &str) -> Fingerprint256 {
    let b: Vec<u64> = s.split('.').map(|h| u64::from_str_radix(h, 16).expect("hex block")).collect();
    assert_eq!(b.len(), 4);
    Fingerprint256::new(b[0], b[1], b[2], b[3])
}

fn element(item: &str) -> TypedValue {
    let (ty, value) = item.split_once(':').expect("element is type:value");
    match ty {
        "null" => TypedValue::Null,
        "bool" => TypedValue::Bool(value == "true"),
        "int" => TypedValue::Int(value.parse().expect("int")),
        "bitmap" => TypedValue::Bitmap(value.parse().expect("bitmap")),
        "float" => TypedValue::Float(f64::from_bits(u64::from_str_radix(value, 16).expect("bits"))),
        "text" => TypedValue::Text(percent_decoded(value)),
        "uuid" => TypedValue::Uuid(Uuid::parse_str(value).expect("uuid")),
        "timestamp" => TypedValue::Timestamp(value.parse().expect("millis")),
        "blob" => TypedValue::Blob(hex_bytes(value)),
        "json" => TypedValue::Json(percent_decoded(value).into_bytes()),
        "hlc" => {
            let p: Vec<i64> = value.split('.').map(|n| n.parse().expect("hlc part")).collect();
            TypedValue::Hlc(HLC { physical_time: p[0], logical_count: p[1] as i32, node_id: p[2] as i32 })
        }
        "fingerprint" => TypedValue::Fingerprint(fingerprint(value)),
        "array" => TypedValue::Array(vec![]),
        other => panic!("unknown element type {other}"),
    }
}

/// The bytes `to_param` sends for `value` into a parameter of type `ty`.
fn bound(value: &TypedValue, ty: &Type) -> Vec<u8> {
    let mut out = postgres::types::private::BytesMut::new();
    match to_param(value).to_sql_checked(ty, &mut out) {
        Ok(IsNull::No) => out.to_vec(),
        Ok(IsNull::Yes) => panic!("{value:?} bound NULL"),
        Err(e) => panic!("{value:?} into {ty}: {e}"),
    }
}

#[test]
fn array_binds_as_the_fixture_json_text() {
    let rows: Vec<_> = fixture_rows().into_iter().filter(|r| r.0 == "array").collect();
    assert_eq!(rows.len(), 14);
    for (_, label, input, expected) in rows {
        let elements = if input == "-" { vec![] } else { input.split(',').map(element).collect() };
        let expected = percent_decoded(&expected);
        assert_eq!(array_json_text(&elements), expected, "{label}");
        assert_eq!(bound(&TypedValue::Array(elements), &Type::TEXT), expected.into_bytes(), "{label}");
    }
}

#[test]
fn json_binds_as_the_fixture_bytes() {
    let rows: Vec<_> = fixture_rows().into_iter().filter(|r| r.0 == "json").collect();
    assert_eq!(rows.len(), 5);
    for (_, label, input, expected) in rows {
        let value = TypedValue::Json(hex_bytes(&input));
        if expected == "error" {
            let mut out = postgres::types::private::BytesMut::new();
            assert!(to_param(&value).to_sql_checked(&Type::JSONB, &mut out).is_err(), "{label}");
            continue;
        }
        assert_eq!(bound(&value, &Type::JSONB), hex_bytes(&expected), "{label}");
        // A JSON or TEXT parameter takes the text without the version byte.
        assert_eq!(bound(&value, &Type::JSON), hex_bytes(&input), "{label}");
        assert_eq!(bound(&value, &Type::TEXT), hex_bytes(&input), "{label}");
    }
}

#[test]
fn fingerprint_binds_as_the_fixture_bytes() {
    let rows: Vec<_> = fixture_rows().into_iter().filter(|r| r.0 == "fingerprint").collect();
    assert_eq!(rows.len(), 4);
    for (_, label, input, expected) in rows {
        let fp = TypedValue::Fingerprint(fingerprint(&input));
        assert_eq!(bound(&fp, &Type::BYTEA), hex_bytes(&expected), "{label}");
    }
}
