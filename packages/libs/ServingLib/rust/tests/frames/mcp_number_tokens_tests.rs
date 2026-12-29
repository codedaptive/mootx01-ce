// codechi:test zit
use std::collections::BTreeMap;

use serving_lib::{swift_serialization_double, JSONRPCResponse, JsonValue};

use super::support::{float_parse_rows, number_token_rows};

fn parsed(literal: &str) -> f64 {
    serde_json::from_str::<serde_json::Value>(literal).unwrap().as_f64().unwrap()
}

#[test]
fn the_request_parser_reads_the_shared_float_vector() {
    let rows = float_parse_rows();
    assert!(rows.len() >= 25);
    for (literal, bits) in rows {
        let parsed = JsonValue::parse(format!("[{literal}]").as_bytes()).unwrap();
        let number = match parsed {
            JsonValue::Array(values) if values.len() == 1 => match values[0] {
                JsonValue::Double(value) => value,
                JsonValue::Integer(value) => value as f64,
                ref value => panic!("{literal}: not a number: {value:?}"),
            },
            value => panic!("{literal}: not a single-item array: {value:?}"),
        };
        assert_eq!(number.to_bits(), bits, "{literal}: Rust gave {number:?}");
    }
}

#[test]
fn swift_serialization_double_writes_each_vector_token() {
    let rows = number_token_rows();
    assert!(rows.len() >= 30);
    for (literal, wire) in rows {
        assert_eq!(swift_serialization_double(parsed(&literal)), wire, "{literal}");
    }
}

#[test]
fn the_reply_frame_writes_each_double_as_the_vector_token() {
    for (literal, wire) in number_token_rows() {
        let result = JsonValue::Object(BTreeMap::from([("x".to_owned(), JsonValue::Double(parsed(&literal)))]));
        let frame = JSONRPCResponse::ok(JsonValue::Integer(1), result).encoded();
        assert_eq!(String::from_utf8(frame).unwrap(), format!(r#"{{"jsonrpc":"2.0","id":1,"result":{{"x":{wire}}}}}"#), "{literal}");
    }
}
