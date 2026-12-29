// codechi:test rit
use super::bookmark_argument;
use serde_json::json;

#[test]
fn bookmark_decodes_strict_base64() {
    for (encoded, expected) in [("Ym9va21hcms=", b"bookmark".as_slice()), ("AAEC/w==", &[0, 1, 2, 255][..])] {
        let fields = json!({"bookmark": encoded});
        assert_eq!(bookmark_argument(fields.as_object().unwrap(), "tool").unwrap(), expected);
    }
}

#[test]
fn bookmark_rejects_missing_wrong_type_empty_and_invalid_base64() {
    for fields in [json!({}), json!({"bookmark": null}), json!({"bookmark": 42}), json!({"bookmark": ""}), json!({"bookmark": "%%%"}), json!({"bookmark": "YQ"})] {
        let error = bookmark_argument(fields.as_object().unwrap(), "example_tool").unwrap_err();
        assert_eq!((error.code, error.message.as_str(), error.data), (-32602, "example_tool: 'bookmark' must be a non-empty base64-encoded string", None));
    }
}
