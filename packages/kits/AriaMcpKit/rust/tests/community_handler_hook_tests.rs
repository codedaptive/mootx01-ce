// codechi:test rit
mod fake_handler;

use std::sync::Arc;

use aria_mcp::{
    community_handler::{AuthenticatedLane, ManagerLaneCapability, CommunityToolHandler, FirstPartyRecallExportability, FirstPartyRecallPolicy},
    dispatcher::Dispatcher,
    estate_registry::EstateRegistry,
};
use serving_lib::{JSONRPCError, JSONRPCRequest, ResponsePayload};
use locus_kit::adjectives::AdjectiveSensitivity;
use serde_json::{json, Value};

use fake_handler::FakeHandler;

fn dispatcher(handler: Option<Arc<dyn CommunityToolHandler>>) -> Dispatcher {
    Dispatcher::new(EstateRegistry::new_inmemory(), "test", "1", "test", None)
        .with_community_handler(handler)
}

fn request(method: &str, params: Value) -> JSONRPCRequest {
    JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params})).unwrap()).unwrap()
}

fn tool_call(name: &str, arguments: Value) -> JSONRPCRequest {
    request("tools/call", json!({"name": name, "arguments": arguments}))
}

#[test]
fn open_lane_does_not_list_community_tools() {
    let handler = Arc::new(FakeHandler::default());
    let list = request("tools/list", json!({}));
    let with = dispatcher(Some(handler)).handle(&list);
    let without = dispatcher(None).handle(&list);
    assert_eq!(with.payload, without.payload);
    let ResponsePayload::Result(result) = with.payload else { panic!("tools/list must succeed") };
    let result = serving_lib::to_sj(result);
    let tools = result["tools"].as_array().unwrap();
    assert!(!tools.iter().any(|entry| entry["name"] == "moot_community_probe"));
}

#[test]
fn open_lane_refuses_community_calls_without_invoking_handler() {
    let handler = Arc::new(FakeHandler::default());
    let response = dispatcher(Some(handler.clone())).handle(&tool_call("moot_community_probe", json!({"query": "hello"})));
    assert!(handler.calls.lock().unwrap().is_empty());
    match response.payload {
        ResponsePayload::Error(_) => {},
        ResponsePayload::Result(result) => assert_eq!(serving_lib::to_sj(result.clone())["isError"], true, "expected refusal: {result:?}"),
    }
}

#[test]
fn authenticated_list_contains_provider_then_exact_community_entries() {
    let response = dispatcher(Some(Arc::new(FakeHandler::default())))
        .handle_authenticated(&request("tools/list", json!({})), &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing()))
        .expect("an id-bearing request is answered");
    let ResponsePayload::Result(result) = response.payload else { panic!("tools/list must succeed") };
    let result = serving_lib::to_sj(result);
    let tools = result["tools"].as_array().unwrap();
    let vectors: Value = serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../Tests/Conformance/first_party_provider_v1_vectors.json"))).unwrap();
    let mut operations: Vec<_> = vectors["operations"].as_array().unwrap().iter().collect();
    operations.sort_by_key(|operation| operation["name"].as_str().unwrap());
    assert_eq!(tools.len(), 30);
    for (tool, operation) in tools[..28].iter().zip(operations) {
        assert_eq!(tool["name"], operation["name"]);
        let annotations = if operation["effect"] == "read" {
            json!({"readOnlyHint":true,"destructiveHint":false,"openWorldHint":false})
        } else {
            json!({"readOnlyHint":false,"destructiveHint":true,"openWorldHint":false})
        };
        assert_eq!(tool["annotations"], annotations);
    }
    assert_eq!(tools[28..], [
        json!({"name": "moot_community_probe", "description": "Probe", "inputSchema": {"type": "object"}}),
        json!({"name": "moot_community_other", "description": "Other", "inputSchema": {"type": "object"}, "outputSchema": {"type": "object"}, "annotations": {"readOnlyHint": true}}),
    ]);
}

#[test]
fn authenticated_community_call_forwards_name_arguments_and_result() {
    let handler = Arc::new(FakeHandler::default());
    let response = dispatcher(Some(handler.clone())).handle_authenticated(
        &tool_call("moot_community_probe", json!({"query": "hello", "limit": 7, "nested": {"active": true}})),
        &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing()),
    ).expect("an id-bearing request is answered");
    assert_eq!(response.payload, ResponsePayload::Result(serving_lib::JsonValue::try_from(json!({"content": [{"type": "text", "text": "community response"}]})).unwrap()));
    assert_eq!(*handler.calls.lock().unwrap(), vec![(
        "moot_community_probe".to_owned(),
        json!({"query": "hello", "limit": 7, "nested": {"active": true}}),
        FirstPartyRecallPolicy::NO_GRANT,
    )]);
}

#[test]
fn authenticated_community_call_defaults_missing_arguments_to_empty_object() {
    let handler = Arc::new(FakeHandler::default());
    let response = dispatcher(Some(handler.clone())).handle_authenticated(
        &request("tools/call", json!({"name": "moot_community_probe"})),
        &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing()),
    ).expect("an id-bearing request is answered");
    assert!(matches!(response.payload, ResponsePayload::Result(_)));
    assert_eq!(*handler.calls.lock().unwrap(), vec![(
        "moot_community_probe".to_owned(),
        json!({}),
        FirstPartyRecallPolicy::NO_GRANT,
    )]);
}

#[test]
fn authenticated_public_tool_is_method_not_found_without_handler_call() {
    let handler = Arc::new(FakeHandler::default());
    let response = dispatcher(Some(handler.clone())).handle_authenticated(
        &tool_call("moot_recall_temporal", json!({})), &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing()))
        .expect("an id-bearing request is answered");
    assert_eq!(response.payload, ResponsePayload::Error(JSONRPCError::new(-32601, "Method not found: moot_recall_temporal")));
    assert!(handler.calls.lock().unwrap().is_empty());
}

#[test]
fn authenticated_community_tool_without_handler_is_method_not_found() {
    let response = dispatcher(None).handle_authenticated(
        &tool_call("moot_community_probe", json!({})), &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing()))
        .expect("an id-bearing request is answered");
    assert_eq!(response.payload, ResponsePayload::Error(JSONRPCError::new(-32601, "Method not found: moot_community_probe")));
}

#[test]
fn manager_session_starts_at_elevated_no_grant() {
    let expected = FirstPartyRecallPolicy::new(AdjectiveSensitivity::Elevated, FirstPartyRecallExportability::Any);
    assert_eq!(FirstPartyRecallPolicy::NO_GRANT, expected);
    assert_eq!(AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing()).recall_policy(), expected);
}
