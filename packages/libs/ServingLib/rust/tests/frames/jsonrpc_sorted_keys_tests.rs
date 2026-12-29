// codechi:test zit
use std::collections::BTreeMap;

use serving_lib::{JSONRPCResponse, JsonValue};

#[test]
fn response_encoding_sorts_eight_keys_by_utf8_bytes() {
    let result = JsonValue::Object(BTreeMap::from([
        ("k".into(), JsonValue::Integer(1)),
        ("\u{1F600}".into(), JsonValue::Integer(2)),
        ("B".into(), JsonValue::Integer(3)),
        ("a".into(), JsonValue::Integer(4)),
        ("0".into(), JsonValue::Integer(5)),
        ("\u{e9}".into(), JsonValue::Integer(6)),
        ("Z".into(), JsonValue::Integer(7)),
        ("\u{FF61}".into(), JsonValue::Integer(8)),
    ]));
    let response = JSONRPCResponse::ok(JsonValue::Integer(8), result);
    assert_eq!(
        response.encoded(),
        "{\"jsonrpc\":\"2.0\",\"id\":8,\"result\":{\"0\":5,\"B\":3,\"Z\":7,\"a\":4,\"k\":1,\"\u{e9}\":6,\"\u{FF61}\":8,\"\u{1F600}\":2}}".as_bytes()
    );
}
