// codechi:test zut
use super::known_fields;
use serde_json::json;

#[test]
fn known_fields_rejects_nonobjects_and_names_first_unknown_key() {
    let value = json!(null);
    let error = known_fields(&value, "tool", &["ok"]).unwrap_err();
    assert_eq!((error.code, error.message.as_str()), (-32602, "tool: arguments must be an object"));
    let value = json!({"z":1,"a":2,"ok":3});
    let error = known_fields(&value, "tool", &["ok"]).unwrap_err();
    assert_eq!((error.code, error.message.as_str()), (-32602, "tool: unknown argument field 'a'"));
}

#[test]
fn known_fields_accepts_listed_fields() {
    let value = json!({"ok":3});
    assert_eq!(known_fields(&value, "tool", &["ok"]).unwrap().get("ok"), Some(&json!(3)));
}
