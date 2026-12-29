// codechi:test rit
use super::text_argument;
use serde_json::json;

#[test]
fn text_returns_nonempty_string_without_trimming() {
    let fields = json!({"displayName": "  Vault  "});
    assert_eq!(text_argument(fields.as_object().unwrap(), "tool", "displayName").unwrap(), "  Vault  ");
}

#[test]
fn text_rejects_missing_wrong_type_and_empty() {
    for fields in [json!({}), json!({"displayName": null}), json!({"displayName": 7}), json!({"displayName": ""})] {
        let error = text_argument(fields.as_object().unwrap(), "example_tool", "displayName").unwrap_err();
        assert_eq!((error.code, error.message.as_str(), error.data), (-32602, "example_tool: 'displayName' must be a non-empty string", None));
    }
}
