// codechi:test rit
use super::Dispatcher;
use crate::estate_registry::EstateRegistry;
use serving_lib::JSONRPCRequest;
use serde_json::json;

#[test]
fn open_lane_tools_lists_every_catalog_tool_unchanged() {
    for memory_tool in [true, false] {
        let dispatcher = Dispatcher::new(EstateRegistry::new_inmemory(), "test", "1", "test", None).with_memory_tool_enabled(memory_tool);
        let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(json!({"jsonrpc":"2.0", "id":1, "method":"tools/list", "params":{}})).unwrap()).unwrap();
        let response: serde_json::Value = serde_json::from_slice(&dispatcher.handle(&request).encoded()).unwrap();
        assert_eq!(response["result"]["tools"], dispatcher.tools, "memory tool: {memory_tool}");
    }
}

#[test]
fn open_lane_tools_lists_a_catalog_tool_nested_130_levels_unchanged() {
    let deep = format!("{}null{}", "[".repeat(130), "]".repeat(130));
    let mut dispatcher = Dispatcher::new(EstateRegistry::new_inmemory(), "test", "1", "test", None);
    dispatcher.tools.as_array_mut().unwrap().push(super::dispatcher_test_support::nested_130_levels());
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(json!({"jsonrpc":"2.0", "id":1, "method":"tools/list", "params":{}})).unwrap()).unwrap();
    let encoded = String::from_utf8(dispatcher.handle(&request).encoded()).unwrap();
    assert!(encoded.ends_with(&format!(",{deep}]}}}}")), "tail: {}", &encoded[encoded.len().saturating_sub(300)..]);
}
