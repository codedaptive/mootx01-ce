// codechi:test zut
use serde_json::json;
use super::compatibility::compatibility;

#[test]
fn compatibility_is_the_current_wire_tuple() {
    assert_eq!(compatibility(), json!({
        "contract_version": "1.3.0",
        "aria_supported_version": "v2",
        "capability_digest": "071b40ea4ca8c4f2df722d102e41ee643bc6c26a3bcdbb2b0a326a42f17c4e47"
    }));
}
