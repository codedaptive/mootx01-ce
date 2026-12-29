// codechi:test rit
use super::Dispatcher;
use crate::{community_handler::{AuthenticatedLane, ManagerLaneCapability}, estate_registry::EstateRegistry};
use serving_lib::JSONRPCRequest;
use serde_json::json;
use std::sync::{Arc, Mutex};
use crate::community_handler::{CommunityToolHandler, FirstPartyRecallPolicy};

#[test]
fn manager_lane_holds_foreground_gate() {
    struct GateHandler {
        gate: genius_locus_kit::ForegroundGate,
        observed: Arc<Mutex<Option<bool>>>,
    }
    impl CommunityToolHandler for GateHandler {
        fn is_community_tool(&self, name: &str) -> bool { name == "moot_community_probe" }
        fn community_tool_list(&self) -> Vec<serde_json::Value> { vec![] }
        fn dispatch(&self, _: &str, _: &serde_json::Value, _: FirstPartyRecallPolicy) -> Result<serde_json::Value, serving_lib::JSONRPCError> {
            *self.observed.lock().unwrap() = Some(self.gate.is_busy());
            Ok(json!({}))
        }
    }
    let dispatcher = Dispatcher::new(EstateRegistry::new_inmemory(), "test", "1", "test", None);
    let gate = dispatcher.foreground_gate.clone();
    let observed = Arc::new(Mutex::new(None));
    let dispatcher = dispatcher.with_community_handler(Some(Arc::new(GateHandler {
        gate: gate.clone(), observed: Arc::clone(&observed),
    })));
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": {"name": "moot_community_probe", "arguments": {}}
    })).unwrap()).unwrap();
    dispatcher.route_authenticated(&request, &AuthenticatedLane::manager_session(&ManagerLaneCapability::issue())).unwrap();
    assert_eq!(*observed.lock().unwrap(), Some(true));
    assert!(!gate.is_busy());
    assert!(gate.last_left_millis().is_some());
}

#[test]
fn authenticated_list_contains_only_provider_tools_without_a_handler() {
    let dispatcher = Dispatcher::new(EstateRegistry::new_inmemory(), "test", "1", "test", None);
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(json!({"jsonrpc":"2.0", "id":1, "method":"tools/list", "params":{}})).unwrap()).unwrap();
    let result = dispatcher.route_authenticated(&request, &AuthenticatedLane::manager_session(&ManagerLaneCapability::issue())).unwrap();
    let tools = result["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 28);
    let vectors: serde_json::Value = serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../Tests/Conformance/first_party_provider_v1_vectors.json"))).unwrap();
    let mut operations: Vec<_> = vectors["operations"].as_array().unwrap().iter().collect();
    operations.sort_by_key(|operation| operation["name"].as_str().unwrap());
    for (tool, operation) in tools.iter().zip(operations) {
        assert_eq!(tool["name"], operation["name"]);
        let annotations = if operation["effect"] == "read" {
            json!({"readOnlyHint":true,"destructiveHint":false,"openWorldHint":false})
        } else {
            json!({"readOnlyHint":false,"destructiveHint":true,"openWorldHint":false})
        };
        assert_eq!(tool["annotations"], annotations);
    }
    assert!(!tools.iter().any(|tool| tool["name"] == "moot_dream"));
}
