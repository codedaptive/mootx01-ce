// codechi:test zut
use super::exact_json_fields;
use serde_json::json;

#[test]
fn object_with_exactly_the_names_gives_its_fields() {
    let fields = exact_json_fields(br#"{"exchange":"e","clientFinal":"f"}"#, &["exchange", "clientFinal"]).unwrap();
    assert_eq!(fields.get("exchange"), Some(&json!("e")));
    assert_eq!(fields.get("clientFinal"), Some(&json!("f")));
}

#[test]
fn missing_extra_or_other_keys_give_none() {
    for body in [r#"{"exchange":"e"}"#, r#"{"exchange":"e","clientFinal":"f","extra":1}"#, r#"{"exchange":"e","other":"f"}"#, "{}"] {
        assert!(exact_json_fields(body.as_bytes(), &["exchange", "clientFinal"]).is_none(), "{body}");
    }
}

#[test]
fn non_objects_and_invalid_json_give_none() {
    for body in ["not json", "[]", "\"exchange\"", "null", ""] {
        assert!(exact_json_fields(body.as_bytes(), &["exchange"]).is_none(), "{body}");
    }
}
