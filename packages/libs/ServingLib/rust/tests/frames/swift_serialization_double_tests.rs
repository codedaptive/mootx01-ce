// codechi:test zit
use serde_json::json;
use serving_lib::{swift_serialization_double, to_sj, wire_json_to_string, JsonValue};

#[test]
fn swift_serialization_double_writes_c_percent_17g() {
    let rows = [
        (1.0, "1"),
        (-0.0, "-0"),
        (0.0, "0"),
        (0.5, "0.5"),
        (0.1, "0.10000000000000001"),
        (1e-5, "1.0000000000000001e-05"),
        (1e16, "10000000000000000"),
        (1e17, "1e+17"),
    ];
    for (value, expected) in rows {
        assert_eq!(swift_serialization_double(value), expected, "{value:e}");
    }
}

#[test]
fn wire_json_to_string_writes_compact_text_with_swift_doubles() {
    let rows = [
        (json!([1.0, 1, 0.5]), "[1,1,0.5]"),
        (to_sj(JsonValue::Array(vec![JsonValue::Double(f64::NAN), JsonValue::Double(f64::INFINITY)])), "[null,null]"),
        (json!({"k": [true, false, null]}), r#"{"k":[true,false,null]}"#),
        (json!(u64::MAX), "18446744073709551615"),
        (json!(i64::MIN), "-9223372036854775808"),
        (json!({"s\n": "a\"b\\c\n\t\r\u{8}\u{c}\u{1}\u{1f}/é\u{7f}"}), "{\"s\\n\":\"a\\\"b\\\\c\\n\\t\\r\\b\\f\\u0001\\u001f/é\u{7f}\"}"),
        (json!({}), "{}"),
        (json!([]), "[]"),
    ];
    for (value, expected) in rows {
        assert_eq!(wire_json_to_string(&value), expected, "{value}");
    }
}
