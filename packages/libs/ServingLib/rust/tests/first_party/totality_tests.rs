// codechi:test zit
use std::collections::BTreeSet;

use serde_json::{json, Value};
use serving_lib::FirstPartyAuthProtocol as P;

#[test]
fn constant_time_comparison() {
    let zeros = [0u8; 32];
    let mut first_differs = zeros;
    first_differs[0] = 1;
    let mut last_differs = zeros;
    last_differs[31] = 1;
    let rows: [(&[u8], &[u8], bool); 7] = [
        (&[1, 2, 3], &[1, 2, 3], true),
        (&[1, 2, 3], &[1, 2, 4], false),
        (&[1, 2, 3], &[1, 2], false),
        (&[], &[1], false),
        (&[], &[], true),
        (&zeros, &first_differs, false),
        (&zeros, &last_differs, false),
    ];
    for (lhs, rhs, equal) in rows {
        assert_eq!(P::constant_time_equals(lhs, rhs), equal, "{lhs:?} vs {rhs:?}");
    }
}

#[test]
fn exact_content_type() {
    let rows = [
        ("application/json", true),
        ("Application/JSON", true),
        ("  application/json  ", true),
        ("\tapplication/json\t", true),
        ("application/json-evil", false),
        ("application/jsonx", false),
        ("application/json; charset=utf-8", false),
        ("application/json;charset=utf-8", false),
        ("text/json", false),
        ("", false),
    ];
    for (value, accepted) in rows {
        assert_eq!(P::is_exact_content_type(value), accepted, "{value:?}");
    }
}

#[test]
fn strict_json_object_refuses_malformed() {
    let expected = BTreeSet::from(["a", "b"]);
    let huge = format!("{{\"a\":\"{}\",\"b\":1}}", "x".repeat(9000));
    let utf16: Vec<u8> = br#"{"a":1,"b":2}"#.iter().flat_map(|b| [*b, 0]).collect();
    let bom: Vec<u8> = [&[0xEF, 0xBB, 0xBF][..], br#"{"a":1,"b":2}"#].concat();
    let rows: [(&str, &[u8], bool); 9] = [
        ("exact keys", br#"{"a":1,"b":2}"#, true),
        ("unknown key", br#"{"a":1,"b":2,"c":3}"#, false),
        ("missing key", br#"{"a":1}"#, false),
        ("duplicate key", br#"{"a":1,"b":2,"a":3}"#, false),
        ("array", b"[1,2]", false),
        ("not json", b"not json", false),
        ("over the cap", huge.as_bytes(), false),
        ("utf-16le", &utf16, false),
        ("utf-8 bom", &bom, false),
    ];
    for (name, data, accepted) in rows {
        let read = P::strict_json_object(data, &expected, P::HANDSHAKE_MAX_BODY_BYTES);
        assert_eq!(read.is_some(), accepted, "{name}");
    }
    let read = P::strict_json_object(br#"{"b":2,"a":"x"}"#, &expected, P::HANDSHAKE_MAX_BODY_BYTES);
    assert_eq!(read.map(Value::Object), Some(json!({"a": "x", "b": 2})));
}

#[test]
fn top_level_key_scanner() {
    let rows: [(&[u8], Option<Vec<&str>>); 5] = [
        (br#"{"a":1,"b":{"a":2},"a":3}"#, Some(vec!["a", "b", "a"])),
        (br#"{"x":{"y":1}}"#, Some(vec!["x"])),
        (br#"{"a\"b":1}"#, Some(vec![r#"a\"b"#])),
        (br#"{"k":["v",{"w":1}],"z":"a:b"}"#, Some(vec!["k", "z"])),
        (b"{", None),
    ];
    for (data, expected) in rows {
        let expected = expected.map(|keys| keys.into_iter().map(String::from).collect::<Vec<_>>());
        assert_eq!(P::top_level_json_keys(data), expected, "{}", String::from_utf8_lossy(data));
    }
}

#[test]
fn exact_u64_is_total() {
    let rows: [(Option<Value>, Option<u64>); 8] = [
        (Some(json!(0)), Some(0)),
        (Some(json!(u64::MAX)), Some(u64::MAX)),
        (Some(json!(-1)), None),
        (Some(json!(i64::MIN)), None),
        (Some(json!(1.5)), None),
        (Some(json!(true)), None),
        (Some(json!("1")), None),
        (None, None),
    ];
    for (value, expected) in rows {
        assert_eq!(P::exact_u64(value.as_ref()), expected, "{value:?}");
    }
    let literal_rows: [(&str, Option<u64>); 18] = [
        ("0", Some(0)),
        ("1.0", Some(1)),
        ("1e2", Some(100)),
        ("1E2", Some(100)),
        ("100.000", Some(100)),
        ("1e15", Some(1_000_000_000_000_000)),
        ("1e16", None),
        ("1e17", None),
        ("1e19", None),
        ("18446744073709551615", Some(18_446_744_073_709_551_615)),
        ("18446744073709551616", None),
        ("-0", Some(0)),
        ("-0.0", Some(0)),
        ("1.5", None),
        ("-1", None),
        ("1000000000000000.5", Some(1_000_000_000_000_000)),
        ("9999999999999998.0", Some(9_999_999_999_999_998)),
        ("123456789012345.6", None),
    ];
    let mismatches: Vec<String> = literal_rows
        .into_iter()
        .filter_map(|(literal, expected)| {
            let object = P::strict_json_object(format!("{{\"n\":{literal}}}").as_bytes(), &BTreeSet::from(["n"]), 64)
                .unwrap_or_else(|| panic!("{literal} did not parse"));
            let actual = P::exact_u64(object.get("n"));
            (actual != expected).then(|| format!("{literal}: expected {expected:?}, got {actual:?}"))
        })
        .collect();
    assert!(mismatches.is_empty(), "{mismatches:#?}");
}
