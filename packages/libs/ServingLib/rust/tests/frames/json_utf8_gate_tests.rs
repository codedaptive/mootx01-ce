// codechi:test zit
use std::collections::BTreeMap;

use serving_lib::{JSONParseError, JSONUTF8Gate, JSONValueError, JsonValue};

const PING: &str = r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#;

fn widened(text: &str, unit: impl Fn(u8) -> Vec<u8>) -> Vec<u8> {
    text.bytes().flat_map(unit).collect()
}

fn with_prefix(prefix: &[u8], rest: Vec<u8>) -> Vec<u8> {
    [prefix.to_vec(), rest].concat()
}

#[test]
fn parse_refuses_a_body_that_is_not_plain_utf8() {
    let not_utf8 = Err(JSONParseError::Value(JSONValueError::NotUtf8));
    let rows: Vec<(&str, Vec<u8>, Result<JsonValue, JSONParseError>)> = vec![
        ("utf16LEPingIsRefused", widened(PING, |b| vec![b, 0]), not_utf8.clone()),
        ("utf16LEBOMIsRefused", with_prefix(&[0xFF, 0xFE], widened(PING, |b| vec![b, 0])), not_utf8.clone()),
        ("utf16BEBOMIsRefused", with_prefix(&[0xFE, 0xFF], widened(PING, |b| vec![0, b])), not_utf8.clone()),
        ("utf32LEIsRefused", widened(PING, |b| vec![b, 0, 0, 0]), not_utf8.clone()),
        ("utf8BOMIsRefused", with_prefix(&[0xEF, 0xBB, 0xBF], PING.as_bytes().to_vec()), not_utf8.clone()),
        ("invalidUTF8InStringIsRefused", [&br#"{"value":""#[..], &[0xFF], br#""}"#].concat(), not_utf8.clone()),
        ("rawNULIsRefused", [&br#"{"value":""#[..], &[0x00], br#""}"#].concat(), not_utf8.clone()),
        (
            "utf8PingIsAccepted",
            PING.as_bytes().to_vec(),
            Ok(JsonValue::Object(BTreeMap::from([
                ("jsonrpc".into(), JsonValue::String("2.0".into())),
                ("id".into(), JsonValue::Integer(1)),
                ("method".into(), JsonValue::String("ping".into())),
            ]))),
        ),
        (
            "multibyteUTF8IsAccepted",
            r#"{"value":"é日本"}"#.as_bytes().to_vec(),
            Ok(JsonValue::Object(BTreeMap::from([("value".into(), JsonValue::String("é日本".into()))]))),
        ),
    ];
    for (name, body, expected) in rows {
        assert_eq!(JsonValue::parse(&body), expected, "{name}");
        assert_eq!(JSONUTF8Gate::require_utf8(&body).is_ok(), expected.is_ok(), "{name}");
    }
}
