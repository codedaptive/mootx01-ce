// codechi:test rit
//! Refusals through the public dispatcher (`Dispatcher::handle`): missing lens
//! arguments, a dataset query that does not fit its handle's schema, a negative
//! federated-recall limit, `tools/call` without a name, an erase of an unknown
//! memory, and a malformed call that must not feed the session counter. Each test
//! is the twin, by name, of the Swift test it cites.

use std::collections::BTreeMap;

use aria_mcp::{
    dispatcher::Dispatcher,
    estate_registry::EstateRegistry,
};
use serving_lib::{JSONRPCError, JSONRPCErrorCode, JSONRPCRequest, JsonValue, ResponsePayload};
use serde_json::{json, Value};

use crate::test_support::SelectedV2Session;

fn arguments(value: Value) -> BTreeMap<String, JsonValue> {
    serving_lib::JsonValue::try_from(value).ok().and_then(|value| value.as_object().cloned()).expect("test arguments are an object")
}

fn session() -> SelectedV2Session {
    SelectedV2Session::new(EstateRegistry::new_inmemory_bare())
}

/// Calls `tool` with no arguments and returns the decode refusal.
fn refusal_without_arguments(tool: &str) -> JSONRPCError {
    session().call(tool, &BTreeMap::new()).expect_err("a missing required argument is refused at decode")
}

// Missing required lens arguments: Swift `AriaV2LensDispatchCoverageTests`.

#[test]
fn anticipate_missing_target_kind_throws() {
    assert_eq!(refusal_without_arguments("moot_lens_anticipate").code, JSONRPCErrorCode::INVALID_PARAMS);
}

#[test]
fn constellation_missing_wing_throws() {
    assert_eq!(refusal_without_arguments("moot_lens_constellation").code, JSONRPCErrorCode::INVALID_PARAMS);
}

#[test]
fn drift_missing_split_at_throws() {
    assert_eq!(refusal_without_arguments("moot_lens_drift").code, JSONRPCErrorCode::INVALID_PARAMS);
}

#[test]
fn rhythm_missing_required_args_throws() {
    assert_eq!(refusal_without_arguments("moot_lens_rhythm").code, JSONRPCErrorCode::INVALID_PARAMS);
}

/// A query is checked against the dataset handle's column names and types
/// before storage runs: a valid query returns its rows; an unknown column, a
/// value of the wrong type, or an unknown `order_by` or `columns` entry is
/// refused. A shape the decoder can judge without the handle (a boolean under
/// `lt`, an unknown sort direction, an empty column name) is -32602 at its path.
/// A mismatch with the handle's schema is the opaque `mobility_unavailable`
/// refusal, not retryable, so the query cannot probe what a dataset holds; the
/// Swift dispatcher turns its lower's error into the same refusal. Twin of
/// Swift `AriaV2DataMobilityDirectTests.datasetQueryUsesHandleSchemaBeforeStorage`.
#[test]
fn dataset_query_uses_handle_schema_before_storage() {
    let session = session();
    let filed = session
        .call("moot_file_dataset", &arguments(json!({
            "name": "typed-query",
            "location": "tests/dataset",
            "columns": [
                {"name": "label", "type": "text"},
                {"name": "score", "type": "int"},
                {"name": "ratio", "type": "float"},
                {"name": "enabled", "type": "bool"},
            ],
            "rows": [
                {"label": "alpha", "score": 7, "ratio": 1.5, "enabled": true},
                {"label": "beta", "score": 2, "ratio": 3.5, "enabled": false},
            ],
        })))
        .expect("filing dispatches");
    assert_eq!(filed["isError"], json!(false), "the dataset files: {filed}");
    let dataset_id = filed["structuredContent"]["data"]["dataset_id"].as_str().expect("a dataset id").to_owned();

    let valid = session
        .call("moot_dataset_query", &arguments(json!({
            "dataset_id": dataset_id,
            "where": {"and": [
                {"col": "score", "op": "gte", "val": 7},
                {"col": "enabled", "op": "eq", "val": true},
            ]},
            "order_by": [{"col": "ratio", "dir": "desc"}],
            "columns": ["label", "score"],
        })))
        .expect("the valid query dispatches");
    assert_eq!(valid["isError"], json!(false), "the valid query succeeds: {valid}");
    assert_eq!(valid["structuredContent"]["data"]["rows_returned"], json!(1), "{valid}");
    assert_eq!(valid["structuredContent"]["data"]["rows"][0], json!({"label": "alpha", "score": 7}), "{valid}");

    let query = |invalid: &Value| {
        let mut query = invalid.clone();
        query["dataset_id"] = json!(dataset_id);
        session.call("moot_dataset_query", &arguments(query))
    };
    for (invalid, path) in [
        (json!({"where": {"col": "enabled", "op": "lt", "val": true}}), "$.where.val"),
        (json!({"order_by": [{"col": "score", "dir": "ascending"}]}), "$.order_by[0].dir"),
        (json!({"columns": [""]}), "$.columns"),
    ] {
        let error = query(&invalid).expect_err("a malformed query is refused at decode");
        assert_eq!(error.code, JSONRPCErrorCode::INVALID_PARAMS, "{invalid}: {error:?}");
        assert_eq!(error.data.as_ref().and_then(|data| data["path"].as_str()), Some(path), "{invalid}: {error:?}");
    }
    for invalid in [
        json!({"where": {"col": "unknown", "op": "neq", "val": 0}}),
        json!({"where": {"col": "enabled", "op": "eq", "val": 1}}),
        json!({"where": {"col": "score", "op": "eq", "val": 7.5}}),
        json!({"where": {"col": "ratio", "op": "eq", "val": "1.5"}}),
        json!({"where": {"col": "label", "op": "eq", "val": 7}}),
        json!({"order_by": [{"col": "unknown", "dir": "asc"}]}),
        json!({"columns": ["unknown"]}),
    ] {
        let result = query(&invalid).expect("a schema mismatch is a tool refusal");
        assert_eq!(result["isError"], json!(true), "{invalid}: {result}");
        assert_eq!(
            result["structuredContent"]["error"],
            json!({
                "code": "mobility_unavailable",
                "message": "The requested data-mobility operation is unavailable in the selected estate.",
                "retryable": false,
            }),
            "{invalid}: {result}"
        );
    }
}

/// A negative `limit` is refused at decode, and the refusal names `limit`.
/// Twin of Swift `HydrationDecodeTests.federatedSearchNegativeLimitThrowsInvalidParams`.
#[test]
fn federated_search_negative_limit_throws_invalid_params() {
    let error = session()
        .call("moot_federated_recall", &arguments(json!({"limit": -1})))
        .expect_err("a negative limit is refused");
    assert_eq!(error.code, JSONRPCErrorCode::INVALID_PARAMS);
    assert!(error.message.contains("limit"), "the refusal names the argument: {}", error.message);
}

/// Twin of Swift `ServerTests.testToolsCallWithoutNameReturnsInvalidParams`.
#[test]
fn tools_call_without_name_returns_invalid_params() {
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(json!({"jsonrpc": "2.0", "id": 40, "method": "tools/call", "params": {}})).unwrap())
        .expect("the request decodes");
    let ResponsePayload::Error(error) = session().dispatcher.handle(&request).payload else {
        panic!("tools/call without a name must be a JSON-RPC error");
    };
    assert_eq!(error.code, JSONRPCErrorCode::INVALID_PARAMS);
    assert_eq!(error.message, "tools/call requires a 'name' parameter");
}

/// An erase naming no stored memory is a tool error result, `memory_not_found`.
/// Twin of Swift `ServerTests.testEraseMemoryForNonexistentIDReturnsIsError`.
#[test]
fn erase_memory_for_nonexistent_id_returns_is_error() {
    let result = session()
        .call("moot_erase_memory", &arguments(json!({
            "memory_id": "6f1c2d3e-4b5a-4c7d-8e9f-0a1b2c3d4e5f",
            "reason": "test erasure of nonexistent row",
            "confirmation": true,
        })))
        .expect("an unknown memory is a tool result, not a protocol error");
    assert_eq!(result["isError"], json!(true), "{result}");
    assert_eq!(result["structuredContent"]["error"]["code"], json!("memory_not_found"), "{result}");
}

/// A call refused at decode does not advance the session counter: after one
/// malformed call, the coaching block still first appears on the 25th admitted
/// call, not the 24th. Twin of Swift
/// `AriaV2ChainAdoptionTests.gate2MalformedArgumentsLeaveSessionCounterAtZero`.
#[test]
fn gate2_malformed_arguments_leave_session_counter_at_zero() {
    let dispatcher = Dispatcher::new(EstateRegistry::new_inmemory_bare(), "ARIA_MCP_Rust", "test", "test-serial", None);
    let call = |tool: &str, args: Value| -> Value {
        let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(json!({
            "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": tool, "arguments": args},
        })).unwrap())
        .expect("the request decodes");
        serde_json::from_slice::<serde_json::Value>(&dispatcher.handle(&request).encoded()).expect("the response serializes")
    };
    let coached = |response: &Value| response["result"]["content"][0]["text"].as_str().unwrap_or("").contains("[Moot coaching");

    let malformed = call("moot_file_memory", json!({"content": "no subject provided"}));
    assert_eq!(malformed["error"]["code"], json!(-32602), "a missing subject is refused at decode: {malformed}");
    for n in 1..=24 {
        let response = call("moot_monitoring_status", json!({}));
        assert!(!coached(&response), "call {n}: the malformed call must not count toward the cadence");
    }
    assert!(coached(&call("moot_monitoring_status", json!({}))), "the 25th admitted call is coached");
}
