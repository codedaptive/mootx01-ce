// codechi:test rit
use serde_json::json;
use super::{admission::dispatch, call_test_support::with_host};
use crate::community_handler::{AuthenticatedLane, ManagerLaneCapability};
use serving_lib::JSONRPCError;

#[test]
fn missing_compatibility_refuses_before_dispatch() {
    with_host(|host| {
        let result = dispatch(host, "moot_memory_list", &json!({"wing":"main"}), None, &AuthenticatedLane::manager_session(&ManagerLaneCapability::issue()));
        assert_eq!(result, Err(JSONRPCError::new(-32602, "stable FirstPartyProvider calls require a matching first_party_provider compatibility record")));
    });
}
