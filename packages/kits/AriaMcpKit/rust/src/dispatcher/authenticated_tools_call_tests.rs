// codechi:test rit
use super::Dispatcher;
use crate::{community_handler::{AuthenticatedLane, ManagerLaneCapability}, estate_registry::EstateRegistry};
use serving_lib::{JSONRPCError, JSONRPCRequest};
use serde_json::json;

#[test]
fn authenticated_call_rejects_public_only_tool() {
    let dispatcher = Dispatcher::new(EstateRegistry::new_inmemory(), "test", "1", "test", None);
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(json!({"jsonrpc":"2.0", "id":1, "method":"tools/call", "params":{"name":"moot_dream"}})).unwrap()).unwrap();
    assert_eq!(dispatcher.authenticated_tools_call(request.params.as_ref(), &AuthenticatedLane::manager_session(&ManagerLaneCapability::issue())),
        Err(JSONRPCError::new(-32601, "Method not found: moot_dream")));
}
