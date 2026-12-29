// codechi:test zut
use super::*;
use serde_json::json;

#[test]
fn version_one_object_is_returned_whole() {
    let root = moot_json_root(br#"{"format_version":1,"records":[]}"#).unwrap();
    assert_eq!(Value::Object(root), json!({"format_version": 1, "records": []}));
}

#[test]
fn other_versions_shapes_and_text_are_refused() {
    for text in [r#"{"format_version":2}"#, r#"{"format_version":"1"}"#, "{}", "[]", "1", "not json", ""] {
        assert_eq!(moot_json_root(text.as_bytes()), None, "{text:?}");
    }
}
