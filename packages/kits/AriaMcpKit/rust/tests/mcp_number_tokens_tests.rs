// codechi:test rit
//! Rust half of the shared vector `Tests/Conformance/mcp_number_tokens_v1.json`.
//! The literals also prove the request side: serde_json,
//! built with `float_roundtrip`, reads each one to the correctly rounded double.
use std::collections::BTreeMap;
use std::io::Cursor;

use serving_lib::{JSONRPCRequest, JSONRPCResponse, JsonValue};
use aria_mcp::server::{run_stdio_loop, ServerConfig};
use aria_mcp::v2::render::{append_id_map_block, append_structured_text};
use serde_json::json;

use crate::double_ids::DOUBLE_IDS;
use crate::ping::ping;

fn rows() -> Vec<(String, String)> {
    let vector: serde_json::Value =
        serde_json::from_str(include_str!("../../Tests/Conformance/mcp_number_tokens_v1.json")).expect("vector");
    assert_eq!(vector["format"], "mcp-number-tokens-v1");
    vector["rows"].as_array().expect("rows").iter()
        .map(|row| (row["literal"].as_str().unwrap().to_owned(), row["wire"].as_str().unwrap().to_owned()))
        .collect()
}

/// The double a literal names, read by the request parser.
fn parsed(literal: &str) -> f64 {
    let value: serde_json::Value = serde_json::from_str(&format!("[{literal}]")).expect("literal parses");
    let number = value[0].as_f64().expect("a number");
    // std's parse is correctly rounded; serde_json must agree bit for bit.
    assert_eq!(number.to_bits(), literal.parse::<f64>().unwrap().to_bits(), "{literal} parsed off");
    number
}

#[test]
fn the_reply_frame_writes_each_double_as_the_vector_token() {
    let table = rows();
    assert!(table.len() >= 30);
    for (literal, wire) in &table {
        let result = JsonValue::Object(BTreeMap::from([("x".to_owned(), JsonValue::Double(parsed(literal)))]));
        let frame = String::from_utf8(JSONRPCResponse::ok(JsonValue::Integer(1), result).encoded()).unwrap();
        assert!(frame.contains(&format!(r#""x":{wire}}}"#)), "{literal}: {frame}");
    }
}

#[test]
fn the_structured_text_block_writes_each_double_as_the_vector_token() {
    for (literal, wire) in rows() {
        let result = append_structured_text(json!({ "content": [], "structuredContent": { "x": parsed(&literal) } }));
        let text = result["content"].as_array().unwrap().last().unwrap()["text"].as_str().unwrap().to_owned();
        assert_eq!(text, format!(r#"{{"x":{wire}}}"#), "{literal}");
    }
}

#[test]
fn the_id_map_block_writes_each_double_as_the_vector_token() {
    for (literal, wire) in rows() {
        let result = append_id_map_block(json!({ "content": [] }), &json!({ "id_map": { "x": parsed(&literal) } }));
        let text = result["content"].as_array().unwrap().last().unwrap()["text"].as_str().unwrap().to_owned();
        assert_eq!(text, format!(r#"{{"id_map":{{"x":{wire}}}}}"#), "{literal}");
    }
}

#[test]
fn the_stdio_server_writes_a_double_as_swift_does() {
    let mut output = Vec::new();
    let input = DOUBLE_IDS.iter().map(|(id, _)| format!("{}\n", ping(id))).collect::<String>();
    run_stdio_loop(Cursor::new(input.into_bytes()), &mut output, ServerConfig::default_inmemory());
    let output = String::from_utf8(output).unwrap();
    assert_eq!(output.lines().count(), DOUBLE_IDS.len());
    for ((id, wire), reply) in DOUBLE_IDS.into_iter().zip(output.lines()) {
        assert!(reply.contains(&format!(r#""id":{wire},"#)), "{id}: {reply}");
    }
}

/// A number past the double range is refused in either sign.
#[test]
fn a_number_past_the_double_range_is_refused() {
    for token in ["1e309", "-1e309", "[-1e309]", r#"{"x":-1e400}"#] {
        assert!(serde_json::from_str::<serde_json::Value>(token).is_err(), "{token}");
    }
    assert_eq!(serde_json::from_str::<serde_json::Value>("-1e308").unwrap().as_f64(), Some(-1e308));
}

/// The request parser (serde_json, then `JSONRPCRequest::decode`) reads every
/// row of the shared float vector `LocusKit/Tests/Conformance/json_float_parse_v1.json`
/// to its bits.
#[test]
fn the_request_parser_reads_the_shared_float_vector() {
    let vector: serde_json::Value =
        serde_json::from_str(include_str!("../../../LocusKit/Tests/Conformance/json_float_parse_v1.json")).expect("vector");
    let rows = vector["rows"].as_array().expect("rows");
    assert!(rows.len() >= 25);
    for row in rows {
        let literal = row["literal"].as_str().unwrap();
        let bits = u64::from_str_radix(row["bits"].as_str().unwrap(), 16).unwrap();
        let frame = JsonValue::parse(
            format!(r#"{{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{{"v":{literal}}}}}"#).as_bytes()).expect("frame");
        let request = JSONRPCRequest::decode(&frame).expect("request");
        let value = request.params.as_ref().and_then(|p| p.as_object()).and_then(|o| o.get("v")).and_then(JsonValue::as_f64);
        assert_eq!(value.map(f64::to_bits), Some(bits), "{literal}");
    }
}
