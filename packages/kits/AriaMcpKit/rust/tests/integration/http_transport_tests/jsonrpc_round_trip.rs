//! JSON-RPC over HTTP POST: initialize, tools/list, a filing found by a later
//! search, a malformed body, and out-of-range `last_n` on `moot_read_journal`.

use super::support::{make_dispatcher, round_trip, round_trip_with_origin};

#[test]
fn http_initialize_round_trips() {
    let (status, body) = round_trip(
        "POST",
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05"}}"#,
    );
    assert_eq!(status, 200);
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(v["jsonrpc"].as_str(), Some("2.0"));
    assert_eq!(v["result"]["serverInfo"]["name"].as_str(), Some("ARIA_MCP_Rust"));
}

#[test]
fn http_tools_list_round_trips() {
    let (status, body) = round_trip("POST", r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#);
    assert_eq!(status, 200);
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let tools = v["result"]["tools"].as_array().expect("tools array");
    assert!(!tools.is_empty());
}

#[test]
fn v2_http_tools_list_and_monitoring_status_round_trip() {
    let dispatcher = make_dispatcher();
    let (list_status, list_body) = round_trip_with_origin(
        &dispatcher, "POST",
        r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#, None,
    );
    assert_eq!(list_status, 200);
    let listed: serde_json::Value = serde_json::from_slice(&list_body).unwrap();
    let listed_names: std::collections::BTreeSet<String> = listed["result"]["tools"]
        .as_array().expect("tools/list array")
        .iter()
        .map(|tool| tool["name"].as_str().expect("tool name").to_owned())
        .collect();
    let selected_names: std::collections::BTreeSet<String> = aria_mcp::v2::catalog::selected_tools()
        .as_array().expect("selected catalog array")
        .iter()
        .map(|tool| tool["name"].as_str().expect("selected tool name").to_owned())
        .collect();
    assert_eq!(listed_names, selected_names);
    assert!(listed_names.contains("moot_monitoring_status"));

    let (call_status, call_body) = round_trip_with_origin(
        &dispatcher, "POST",
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"moot_monitoring_status","arguments":{}}}"#, None,
    );
    assert_eq!(call_status, 200);
    let called: serde_json::Value = serde_json::from_slice(&call_body).unwrap();
    assert_eq!(called["result"]["structuredContent"]["surface_version"], "v2");
    assert_eq!(called["result"]["structuredContent"]["tool"], "moot_monitoring_status");
    assert_eq!(called["result"]["structuredContent"]["meta"]["effect"], "read");
}

/// Guard, not fail-first: an impatient HTTP filing is found by a subsequent HTTP search.
#[test]
fn http_file_memory_then_search_finds_the_filing() {
    let dispatcher = make_dispatcher();
    let filing = serde_json::json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": {"name": "moot_file_memory", "arguments": {
            "content": "copperotter field observation about a river",
            "subject": "River observation.", "location": "guard/notes", "impatient": true
        }}
    }).to_string();
    let (status, body) = round_trip_with_origin(&dispatcher, "POST", &filing, None);
    assert_eq!(status, 200, "filing HTTP status");
    let filed: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(filed["result"]["isError"], false, "filing: {filed}");
    let id = filed["result"]["structuredContent"]["data"]["memory_id"]
        .as_str().expect("filing returns a memory id");

    let search = serde_json::json!({
        "jsonrpc": "2.0", "id": 2, "method": "tools/call",
        "params": {"name": "moot_memory_search", "arguments": {"query": "copperotter"}}
    }).to_string();
    let (status, body) = round_trip_with_origin(&dispatcher, "POST", &search, None);
    assert_eq!(status, 200, "search HTTP status");
    let searched: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(searched["result"]["isError"], false, "search: {searched}");
    let rows = searched["result"]["structuredContent"]["data"]["results"]
        .as_array().expect("search returns results");
    assert!(rows.iter().any(|row| row["memory_id"] == id), "filing must appear in search: {searched}");
}

#[test]
fn http_malformed_body_returns_parse_error() {
    let (status, body) = round_trip("POST", "this is not json");
    assert_eq!(status, 200);
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(v["error"]["code"].as_i64(), Some(-32700));
}

// ── last_n negative / zero / huge clamped in moot_read_journal ──

#[test]
fn read_journal_negative_last_n_returns_invalid_params() {
    // last_n=-1 must return a JSON-RPC invalidParams error (-32602).
    // An unchecked -1 would reach SQLite as LIMIT -1, which returns all rows.
    let (status, body) = round_trip(
        "POST",
        r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"moot_read_journal","arguments":{"last_n":-1}}}"#,
    );
    assert_eq!(status, 200, "JSON-RPC errors are always HTTP 200");
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let code = v["error"]["code"].as_i64().expect("must have error.code; got result instead");
    assert_eq!(code, -32602, "expected invalidParams (-32602); got {code}");
}

#[test]
fn read_journal_zero_last_n_returns_invalid_params() {
    let (status, body) = round_trip(
        "POST",
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"moot_read_journal","arguments":{"last_n":0}}}"#,
    );
    assert_eq!(status, 200);
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let code = v["error"]["code"].as_i64().expect("must have error.code");
    assert_eq!(code, -32602);
}
