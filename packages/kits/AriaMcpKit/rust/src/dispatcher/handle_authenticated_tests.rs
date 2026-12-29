// codechi:test rit
use std::sync::{Arc, Mutex};

use serde_json::{json, Value};

use crate::{
    community_handler::{AuthenticatedLane, ManagerLaneCapability, CommunityToolHandler, FirstPartyRecallPolicy},
    dispatcher::Dispatcher,
    estate_registry::EstateRegistry,
    server::{dispatcher_from_config, ServerConfig},
};
use serving_lib::{JSONRPCError, JSONRPCRequest, ResponsePayload};

#[derive(Default)]
struct FakeHandler {
    policies: Mutex<Vec<FirstPartyRecallPolicy>>,
}

impl CommunityToolHandler for FakeHandler {
    fn is_community_tool(&self, name: &str) -> bool {
        name == "moot_community_probe"
    }

    fn community_tool_list(&self) -> Vec<Value> {
        vec![json!({"name": "moot_community_probe", "description": "Probe", "inputSchema": {"type": "object"}})]
    }

    fn dispatch(&self, _name: &str, _arguments: &Value, policy: FirstPartyRecallPolicy) -> Result<Value, JSONRPCError> {
        self.policies.lock().unwrap().push(policy);
        Ok(json!({"content": []}))
    }
}

fn request(method: &str, params: Value) -> JSONRPCRequest {
    JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params})).unwrap()).unwrap()
}

#[test]
fn u1_manager_ping_returns_empty_result() {
    let dispatcher = dispatcher_from_config(ServerConfig::default_inmemory(), None);
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(json!({"jsonrpc":"2.0","id":7,"method":"ping"})).unwrap()).unwrap();
    let response = dispatcher.handle_authenticated(&request, &AuthenticatedLane::manager_session(&ManagerLaneCapability::issue()))
        .expect("an id-bearing request is answered");
    let ResponsePayload::Result(result) = response.payload else { panic!("ping must not return an error") };
    let result = serving_lib::to_sj(result);
    assert_eq!(result, json!({}));
}

#[test]
fn manager_ping_notification_gets_no_reply() {
    let dispatcher = dispatcher_from_config(ServerConfig::default_inmemory(), None);
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(json!({"jsonrpc":"2.0","method":"ping"})).unwrap()).unwrap();
    assert!(dispatcher.handle_authenticated(&request, &AuthenticatedLane::manager_session(&ManagerLaneCapability::issue())).is_none());
}

#[test]
fn manager_ping_with_null_id_is_answered() {
    let dispatcher = dispatcher_from_config(ServerConfig::default_inmemory(), None);
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(json!({"jsonrpc":"2.0","id":null,"method":"ping"})).unwrap()).unwrap();
    let response = dispatcher.handle_authenticated(&request, &AuthenticatedLane::manager_session(&ManagerLaneCapability::issue()))
        .expect("an id-bearing request is answered");
    let ResponsePayload::Result(result) = response.payload else { panic!("ping must not return an error") };
    let result = serving_lib::to_sj(result);
    assert_eq!(result, json!({}));
}

#[test]
fn manager_community_policy_stays_no_grant_under_live_secret_grant() {
    let handler = Arc::new(FakeHandler::default());
    let dispatcher = Dispatcher::new(EstateRegistry::new_inmemory(), "test", "1", "test", None)
        .with_community_handler(Some(handler.clone()));
    let call = request("tools/call", json!({"name": "moot_community_probe", "arguments": {}}));
    let lane = AuthenticatedLane::manager_session(&ManagerLaneCapability::issue());
    assert!(matches!(dispatcher.handle_authenticated(&call, &lane).expect("an id-bearing request is answered").payload, ResponsePayload::Result(_)));
    dispatcher.sensitivity_ledger.grant_secret(i64::MAX - 1_800_000);
    assert!(dispatcher.sensitivity_ledger.is_secret_granted(0));
    assert!(matches!(dispatcher.handle_authenticated(&call, &lane).expect("an id-bearing request is answered").payload, ResponsePayload::Result(_)));
    assert_eq!(*handler.policies.lock().unwrap(), vec![FirstPartyRecallPolicy::NO_GRANT, FirstPartyRecallPolicy::NO_GRANT]);
}

#[test]
fn server_config_carries_community_handler_to_authenticated_list() {
    let mut config = ServerConfig::default_inmemory();
    config.community_handler = Some(Arc::new(FakeHandler::default()));
    let response = dispatcher_from_config(config, None).handle_authenticated(
        &request("tools/list", json!({})), &AuthenticatedLane::manager_session(&ManagerLaneCapability::issue()))
        .expect("an id-bearing request is answered");
    let ResponsePayload::Result(result) = response.payload else { panic!("tools/list must succeed") };
    let result = serving_lib::to_sj(result);
    let tools = result["tools"].as_array().unwrap();
    assert_provider_names(&tools[..28]);
    assert_eq!(tools.len(), 29);
    assert_eq!(tools[28], json!({"name": "moot_community_probe", "description": "Probe", "inputSchema": {"type": "object"}}));
}

fn assert_provider_names(tools: &[Value]) {
    let vectors: Value = serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../Tests/Conformance/first_party_provider_v1_vectors.json"))).unwrap();
    let mut operations: Vec<_> = vectors["operations"].as_array().unwrap().iter().collect();
    operations.sort_by_key(|operation| operation["name"].as_str().unwrap());
    assert_eq!(tools.len(), 28);
    for (tool, operation) in tools.iter().zip(operations) {
        assert_eq!(tool["name"], operation["name"]);
        let annotations = if operation["effect"] == "read" {
            json!({"readOnlyHint":true,"destructiveHint":false,"openWorldHint":false})
        } else {
            json!({"readOnlyHint":false,"destructiveHint":true,"openWorldHint":false})
        };
        assert_eq!(tool["annotations"], annotations);
    }
}

#[test]
fn server_config_without_handler_lists_provider_tools() {
    let config = ServerConfig::default_inmemory();
    assert!(config.community_handler.is_none());
    let response = dispatcher_from_config(config, None).handle_authenticated(
        &request("tools/list", json!({})), &AuthenticatedLane::manager_session(&ManagerLaneCapability::issue()))
        .expect("an id-bearing request is answered");
    let ResponsePayload::Result(result) = response.payload else { panic!("tools/list must succeed") };
    let result = serving_lib::to_sj(result);
    assert_provider_names(result["tools"].as_array().unwrap());
}
