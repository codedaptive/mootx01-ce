use aria_mcp::community_handler::{AuthenticatedLane, ManagerLaneCapability};
use serde_json::json;

use super::first_party_provider_support::manager_result;

#[test]
fn move_memory_without_wing_placement_read_failure_is_mutation_unavailable() {
    let (session, id) = super::fixture();
    let result = manager_result(
        &session.dispatcher,
        &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing()),
        "moot_move_memory",
        json!({"id": id, "location": "new room"}),
    );
    assert_eq!(result["isError"], true, "{result}");
    assert_eq!(result["structuredContent"]["error"]["code"], "mutation_unavailable", "{result}");
    assert_eq!(result["structuredContent"]["error"]["message"], "The requested mutation is unavailable in the selected estate.", "{result}");
    assert_eq!(result["structuredContent"]["error"]["retryable"], false, "{result}");
}
