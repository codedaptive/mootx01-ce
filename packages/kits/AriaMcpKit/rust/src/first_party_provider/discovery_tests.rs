// codechi:test zut
use serde_json::json;
use super::discovery::discovery;

#[test]
fn discovery_reports_the_current_provider_contract() {
    assert_eq!(discovery(), json!({
        "provider": "FirstPartyProvider",
        "contract_version": "1.3.0",
        "aria_supported_version": "v2",
        "capabilities": ["memory.capture", "memory.read", "memory.mutate", "memory.connect", "connection.read", "fact.capture", "fact.read", "fact.review", "fact.retire", "journal.read", "recall.precise", "cognition.review", "estate.inspect"],
        "capability_digest": "071b40ea4ca8c4f2df722d102e41ee643bc6c26a3bcdbb2b0a326a42f17c4e47"
    }));
}
