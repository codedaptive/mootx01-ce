// codechi:test zit
use crate::manifest_json_value::ManifestJsonValue as Value;
use std::collections::BTreeMap;

#[test]
fn control_escapes() {
    let value = Value::String("\u{08}\u{0c}\r\u{1f}\n\t\u{01}\"\\/é".into());
    assert_eq!(value.canonical_json(), r#""\b\f\r\u001f\n\t\u0001\"\\/é""#);
}

#[test]
fn nested_values_are_compact() {
    let value = Value::Object(BTreeMap::from([(
        "nested".into(),
        Value::Object(BTreeMap::from([(
            "array".into(),
            Value::Array(vec![Value::Null, Value::Bool(true), Value::Bool(false)]),
        )])),
    )]));
    assert_eq!(value.canonical_json(), r#"{"nested":{"array":[null,true,false]}}"#);
}

#[test]
fn number_text_is_verbatim() {
    let value = Value::Array(vec![
        Value::Number("7.0".into()),
        Value::Number("1e2".into()),
        Value::Number("1.0e+02".into()),
    ]);
    assert_eq!(value.canonical_json(), "[7.0,1e2,1.0e+02]");
}

#[test]
fn keys_sort_by_utf8_bytes() {
    let value = Value::Object(BTreeMap::from([
        ("😀".into(), Value::Number("5".into())),
        ("z".into(), Value::Number("3".into())),
        ("a".into(), Value::Number("1".into())),
        ("～".into(), Value::Number("4".into())),
        ("b".into(), Value::Number("2".into())),
        ("e\u{0301}".into(), Value::Number("6".into())),
        ("f".into(), Value::Number("7".into())),
        ("é".into(), Value::Number("8".into())),
        ("B".into(), Value::Number("9".into())),
    ]));
    assert_eq!(
        value.canonical_json(),
        "{\"B\":9,\"a\":1,\"b\":2,\"e\u{0301}\":6,\"f\":7,\"z\":3,\"é\":8,\"～\":4,\"😀\":5}"
    );
}
