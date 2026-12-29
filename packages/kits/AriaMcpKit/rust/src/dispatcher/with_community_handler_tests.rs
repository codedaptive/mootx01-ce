// codechi:test rit
use std::sync::Arc;
use serde_json::{json, Value};
use super::dispatcher_test_support::{nested_130_levels_around, nested_object_130_levels, ListHandler};
use super::Dispatcher;
use crate::{
    community_handler::{AuthenticatedLane, ManagerLaneCapability},
    estate_registry::EstateRegistry,
};
use serving_lib::JSONRPCRequest;

#[test]
fn installing_handler_adds_its_tool_to_authenticated_list() {
    let dispatcher = Dispatcher::new(EstateRegistry::new_inmemory(), "test", "1", "test", None)
        .with_community_handler(Some(Arc::new(ListHandler(vec![json!({"name":"moot_community_probe"})]))));
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(json!({"jsonrpc":"2.0", "id":1, "method":"tools/list", "params":{}})).unwrap()).unwrap();
    let result = dispatcher.route_authenticated(&request, &AuthenticatedLane::manager_session(&ManagerLaneCapability::issue())).unwrap();
    let tools = result["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 29);
    assert_eq!(tools[28]["name"], "moot_community_probe");
}

#[test]
fn authenticated_list_lists_a_community_tool_nested_130_levels_unchanged() {
    let deep_named = json!({"name":"moot_community_deep","inputSchema":nested_130_levels_around(json!("inputSchema")),"outputSchema":nested_130_levels_around(json!("outputSchema")),"annotations":nested_130_levels_around(json!("annotations"))});
    let deep_unnamed = json!({"schema":nested_object_130_levels()});
    let probe = json!({"name":"moot_community_probe"});
    let cases: [(&str, Vec<Value>); 2] = [
        ("named deep tool beside a good one", vec![deep_named, probe.clone()]),
        ("unnamed deep tool beside a good one", vec![deep_unnamed, probe]),
    ];
    for (row, list) in cases {
        let dispatcher = Dispatcher::new(EstateRegistry::new_inmemory(), "test", "1", "test", None)
            .with_community_handler(Some(Arc::new(ListHandler(list.clone()))));
        let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(json!({"jsonrpc":"2.0", "id":1, "method":"tools/list", "params":{}})).unwrap()).unwrap();
        let result = dispatcher.route_authenticated(&request, &AuthenticatedLane::manager_session(&ManagerLaneCapability::issue())).unwrap();
        let tools = result["tools"].as_array().unwrap();
        assert_eq!(tools[28..], list[..], "row: {row}");
    }
}

#[test]
fn authenticated_call_returns_a_community_result_nested_130_levels_unchanged() {
    let deep = format!("{}null{}", "[".repeat(130), "]".repeat(130));
    let dispatcher = Dispatcher::new(EstateRegistry::new_inmemory(), "test", "1", "test", None)
        .with_community_handler(Some(Arc::new(super::dispatcher_test_support::DeepCallHandler)));
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(json!({"jsonrpc":"2.0", "id":1, "method":"tools/call", "params":{"name":"moot_community_probe", "arguments":{}}})).unwrap()).unwrap();
    let response = dispatcher.handle_authenticated(&request, &AuthenticatedLane::manager_session(&ManagerLaneCapability::issue())).unwrap();
    assert_eq!(String::from_utf8(response.encoded()).unwrap(), format!(r#"{{"jsonrpc":"2.0","id":1,"result":{deep}}}"#));
}
