// codechi:test zut
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, PartialEq, Debug)]
struct Field {
    #[serde(with = "super")]
    value: Vec<u8>,
}

#[test]
fn writes_standard_padded_base64() {
    let text = serde_json::to_string(&Field { value: vec![255, 254] }).unwrap();
    assert_eq!(text, r#"{"value":"//4="}"#);
}

#[test]
fn reads_standard_base64() {
    let field: Field = serde_json::from_str(r#"{"value":"ECAw"}"#).unwrap();
    assert_eq!(field.value, [16, 32, 48]);
}

#[test]
fn refuses_text_that_is_not_strict_base64() {
    for text in [r#"{"value":"ECA"}"#, r#"{"value":"EC-w"}"#, r#"{"value":" ECAw"}"#, r#"{"value":3}"#] {
        assert!(serde_json::from_str::<Field>(text).is_err(), "{text}");
    }
}
