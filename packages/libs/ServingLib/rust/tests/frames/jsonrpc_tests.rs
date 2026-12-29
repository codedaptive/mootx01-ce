// codechi:test zit
use std::collections::BTreeMap;

use serde_json::json;
use serving_lib::{
    json_value_from_serde_total, proxy_is_jsonrpc_response, to_sj, JSONParseError, JSONRPCError, JSONRPCErrorCode,
    JSONRPCRequest, JSONRPCResponse, JSONValueError, JsonValue,
};

use super::support::{jv, nested_arrays, nested_object_value, nested_objects, nested_value};

#[test]
fn to_sj_writes_each_variant() {
    let rows = [
        (JsonValue::Double(f64::INFINITY), json!(null)),
        (JsonValue::Double(f64::NAN), json!(null)),
        (JsonValue::Double(1.5), json!(1.5)),
        (JsonValue::Integer(100), json!(100)),
        (JsonValue::Null, json!(null)),
        (JsonValue::Bool(true), json!(true)),
        (JsonValue::String("s".into()), json!("s")),
        (JsonValue::Array(vec![JsonValue::Integer(1), JsonValue::Null]), json!([1, null])),
        (JsonValue::Object(BTreeMap::from([("k".into(), JsonValue::Double(-0.25))])), json!({"k": -0.25})),
    ];
    for (value, expected) in rows {
        let written = to_sj(value.clone());
        assert_eq!(written, expected, "{value:?}");
        assert_eq!(written.is_i64(), expected.is_i64(), "{value:?}");
    }
}

#[test]
fn try_from_converts_a_serde_value() {
    let rows: Vec<(serde_json::Value, Result<JsonValue, JSONValueError>)> = vec![
        (json!(7), Ok(JsonValue::Integer(7))),
        (json!(2.5), Ok(JsonValue::Double(2.5))),
        (json!(1.0), Ok(JsonValue::Double(1.0))),
        (json!(u64::MAX), Ok(JsonValue::Double(18_446_744_073_709_551_616.0))),
        (
            json!({"a": [null, true, "s"]}),
            Ok(JsonValue::Object(BTreeMap::from([(
                "a".into(),
                JsonValue::Array(vec![JsonValue::Null, JsonValue::Bool(true), JsonValue::String("s".into())]),
            )]))),
        ),
        (nested_arrays(127), Ok(nested_value(127))),
        (nested_arrays(128), Err(JSONValueError::NestingTooDeep { deepest_accepted: 127 })),
        (json!({"a": nested_arrays(127)}), Err(JSONValueError::NestingTooDeep { deepest_accepted: 127 })),
    ];
    for (input, expected) in rows {
        assert_eq!(JsonValue::try_from(input.clone()), expected, "{input}");
    }
}

#[test]
fn json_value_from_serde_total_converts_any_depth() {
    let rows = [
        ("130 levels", nested_arrays(130), nested_value(130)),
        ("130-level object", nested_objects(130), nested_object_value(130)),
        ("-42", json!(-42), JsonValue::Integer(-42)),
        ("u64 max", json!(u64::MAX), JsonValue::Double(18_446_744_073_709_551_616.0)),
        (
            "mixed object",
            json!({"a": [null, true, "s", 7, 2.5]}),
            JsonValue::Object(BTreeMap::from([(
                "a".into(),
                JsonValue::Array(vec![
                    JsonValue::Null,
                    JsonValue::Bool(true),
                    JsonValue::String("s".into()),
                    JsonValue::Integer(7),
                    JsonValue::Double(2.5),
                ]),
            )])),
        ),
    ];
    for (name, input, expected) in rows {
        assert_eq!(json_value_from_serde_total(input.clone()), expected, "row {name}");
    }
    assert_eq!(to_sj(json_value_from_serde_total(nested_arrays(130))), nested_arrays(130));
    assert_eq!(to_sj(json_value_from_serde_total(nested_objects(130))), nested_objects(130));
}

#[test]
fn parse_reads_or_refuses_a_body() {
    let rows: [(&[u8], Option<JsonValue>); 6] = [
        (b"-1e308", Some(JsonValue::Double(-1e308))),
        (b"1e309", None),
        (b"-1e309", None),
        (b"[-1e309]", None),
        (br#"{"x":-1e400}"#, None),
        (b"{", None),
    ];
    for (body, expected) in rows {
        let parsed = JsonValue::parse(body);
        match expected {
            Some(value) => assert_eq!(parsed, Ok(value), "{body:?}"),
            None => assert!(matches!(parsed, Err(JSONParseError::Syntax(_))), "{body:?}: {parsed:?}"),
        }
    }
}

#[test]
fn decode_reads_a_request_envelope() {
    let request = |id: Option<JsonValue>, method: &str, params: Option<JsonValue>| {
        Some(JSONRPCRequest { jsonrpc: "2.0".into(), id, method: method.into(), params })
    };
    let rows = [
        (json!({"jsonrpc": "2.0", "id": "req-1", "method": "ping"}), request(Some(JsonValue::String("req-1".into())), "ping", None)),
        (json!({"jsonrpc": "2.0", "id": 1, "method": "ping"}), request(Some(JsonValue::Integer(1)), "ping", None)),
        (json!({"jsonrpc": "2.0", "id": null, "method": "ping"}), request(Some(JsonValue::Null), "ping", None)),
        (json!({"jsonrpc": "2.0", "method": "notifications/initialized"}), request(None, "notifications/initialized", None)),
        (json!({"jsonrpc": "2.0", "id": 2, "method": "m", "params": {"k": 1}}), request(Some(JsonValue::Integer(2)), "m", Some(jv(json!({"k": 1}))))),
        (json!({"jsonrpc": "1.0", "id": 1, "method": "ping"}), None),
        (json!({"id": 1, "method": "ping"}), None),
        (json!({"jsonrpc": "2.0", "id": 1}), None),
        (json!({"jsonrpc": "2.0", "id": 1, "method": 5}), None),
        (json!([1]), None),
    ];
    for (raw, expected) in rows {
        let decoded = JSONRPCRequest::decode(&jv(raw.clone()));
        assert_eq!(decoded, expected, "{raw}");
        if let Some(decoded) = decoded {
            assert_eq!(decoded.is_notification(), raw.get("id").is_none(), "{raw}");
        }
    }
}

#[test]
fn encoded_writes_the_response_frame() {
    let rows = [
        (
            "ok integer id",
            JSONRPCResponse::ok(JsonValue::Integer(1), jv(json!({"ok": true}))),
            r#"{"jsonrpc":"2.0","id":1,"result":{"ok":true}}"#,
        ),
        (
            "method not found",
            JSONRPCResponse::failure(JsonValue::Integer(1), JSONRPCError::new(JSONRPCErrorCode::METHOD_NOT_FOUND, "no such method")),
            r#"{"jsonrpc":"2.0","id":1,"error":{"code":-32601,"message":"no such method"}}"#,
        ),
        (
            "invalid params with object data",
            JSONRPCResponse::failure(
                JsonValue::String("a".into()),
                JSONRPCError { code: JSONRPCErrorCode::INVALID_PARAMS, message: "m".into(), data: Some(json!({"k": 1})) },
            ),
            r#"{"jsonrpc":"2.0","id":"a","error":{"code":-32602,"message":"m","data":{"k":1}}}"#,
        ),
        (
            "parse error with null id",
            JSONRPCResponse::failure(JsonValue::Null, JSONRPCError::new(JSONRPCErrorCode::PARSE_ERROR, "Parse error")),
            r#"{"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"Parse error"}}"#,
        ),
        (
            "double id and result",
            JSONRPCResponse::ok(JsonValue::Double(0.1), JsonValue::Double(1.0)),
            r#"{"jsonrpc":"2.0","id":0.10000000000000001,"result":1}"#,
        ),
        (
            "sorted result object",
            JSONRPCResponse::ok(JsonValue::Integer(2), jv(json!({"b": 1, "a": 2}))),
            r#"{"jsonrpc":"2.0","id":2,"result":{"a":2,"b":1}}"#,
        ),
        (
            "sorted nested object",
            JSONRPCResponse::ok(JsonValue::Integer(5), jv(json!({"b": {"d": 1, "c": [{"f": 1, "e": 2}]}, "a": 2}))),
            r#"{"jsonrpc":"2.0","id":5,"result":{"a":2,"b":{"c":[{"e":2,"f":1}],"d":1}}}"#,
        ),
        (
            "byte-ordered mixed case",
            JSONRPCResponse::ok(JsonValue::Integer(6), jv(json!({"a": 1, "B": 2}))),
            r#"{"jsonrpc":"2.0","id":6,"result":{"B":2,"a":1}}"#,
        ),
        (
            "byte-ordered non-ASCII",
            JSONRPCResponse::ok(JsonValue::Integer(7), jv(json!({"\u{1F600}": 1, "\u{FF61}": 2}))),
            r#"{"jsonrpc":"2.0","id":7,"result":{"｡":2,"😀":1}}"#,
        ),
        (
            "large integer data",
            JSONRPCResponse::failure(
                JsonValue::Integer(3),
                JSONRPCError { code: JSONRPCErrorCode::INTERNAL_ERROR, message: "m".into(), data: Some(json!(u64::MAX)) },
            ),
            r#"{"jsonrpc":"2.0","id":3,"error":{"code":-32603,"message":"m","data":1.8446744073709552e+19}}"#,
        ),
        (
            "explicit null data",
            JSONRPCResponse::failure(
                JsonValue::Integer(4),
                JSONRPCError { code: JSONRPCErrorCode::INTERNAL_ERROR, message: "m".into(), data: Some(serde_json::Value::Null) },
            ),
            r#"{"jsonrpc":"2.0","id":4,"error":{"code":-32603,"message":"m","data":null}}"#,
        ),
    ];
    let mut failures = Vec::new();
    for (name, response, expected) in rows {
        let actual = String::from_utf8(response.encoded()).unwrap();
        if actual != expected {
            failures.push(format!("row {name}: expected {expected}, got {actual}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn encoded_writes_the_request_frame() {
    let request = |id: Option<JsonValue>, method: &str, params: Option<JsonValue>| JSONRPCRequest {
        jsonrpc: "2.0".into(),
        id,
        method: method.into(),
        params,
    };
    let rows = [
        ("integer id", request(Some(JsonValue::Integer(1)), "ping", None), r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#),
        (
            "notification",
            request(None, "notifications/initialized", None),
            r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        ),
        (
            "string id with params",
            request(
                Some(JsonValue::String("a".into())),
                "tools/call",
                Some(JsonValue::Object(BTreeMap::from([("k".into(), JsonValue::Double(0.1))]))),
            ),
            r#"{"jsonrpc":"2.0","id":"a","method":"tools/call","params":{"k":0.10000000000000001}}"#,
        ),
        ("null id", request(Some(JsonValue::Null), "m", None), r#"{"jsonrpc":"2.0","id":null,"method":"m"}"#),
    ];
    let mut failures = Vec::new();
    for (name, request, expected) in rows {
        let actual = String::from_utf8(request.encoded()).unwrap();
        if actual != expected {
            failures.push(format!("row {name}: expected {expected}, got {actual}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn error_codes_match_the_wire_contract() {
    let rows = [
        (JSONRPCErrorCode::PARSE_ERROR, -32700),
        (JSONRPCErrorCode::INVALID_REQUEST, -32600),
        (JSONRPCErrorCode::METHOD_NOT_FOUND, -32601),
        (JSONRPCErrorCode::INVALID_PARAMS, -32602),
        (JSONRPCErrorCode::INTERNAL_ERROR, -32603),
        (JSONRPCErrorCode::TOOL_DISPATCH_FAILURE, -32010),
    ];
    for (code, expected) in rows {
        assert_eq!(code, expected);
    }
}

#[test]
fn as_i64_reads_a_whole_number_exactly() {
    let rows = [
        (JsonValue::Integer(7), Some(7)),
        (JsonValue::Double(42.0), Some(42)),
        (JsonValue::Double(0.0), Some(0)),
        (JsonValue::Double(-9_223_372_036_854_775_808.0), Some(i64::MIN)),
        (JsonValue::Double(9_223_372_036_854_775_808.0), None),
        (JsonValue::Double(42.5), None),
        (JsonValue::Double(1e100), None),
        (JsonValue::Double(-1e100), None),
        (JsonValue::Double(f64::INFINITY), None),
        (JsonValue::Double(f64::NAN), None),
        (JsonValue::String("7".into()), None),
    ];
    for (value, expected) in rows {
        assert_eq!(value.as_i64(), expected, "{value:?}");
    }
}

#[test]
fn proxy_is_jsonrpc_response_shape() {
    let rows: [(&str, &[u8], bool); 13] = [
        ("result object", br#"{"jsonrpc":"2.0","id":7,"result":{}}"#, true),
        ("error object", br#"{"jsonrpc":"2.0","id":7,"error":{"code":-32700,"message":"Parse error"}}"#, true),
        ("id null with error", br#"{"jsonrpc":"2.0","id":null,"error":{"code":-32600,"message":"x"}}"#, true),
        ("missing jsonrpc", br#"{"id":7,"result":{}}"#, false),
        ("jsonrpc 1.0", br#"{"jsonrpc":"1.0","id":7,"result":{}}"#, false),
        ("jsonrpc as number 2.0", br#"{"jsonrpc":2.0,"id":7,"result":{}}"#, false),
        ("no id", br#"{"jsonrpc":"2.0","result":{}}"#, false),
        ("both result and error", br#"{"jsonrpc":"2.0","id":7,"result":{},"error":{"code":1,"message":"x"}}"#, false),
        ("neither: a request", br#"{"jsonrpc":"2.0","id":7,"method":"tools/list"}"#, false),
        ("top-level array of a response", br#"[{"jsonrpc":"2.0","id":7,"result":{}}]"#, false),
        ("not json", b"not json", false),
        ("invalid UTF-8", b"\xff\xfe", false),
        ("empty", b"", false),
    ];
    for (name, body, expected) in rows {
        assert_eq!(proxy_is_jsonrpc_response(body), expected, "{name}");
    }
}
