// codechi:test zit
use super::parse_status;
use crate::obsidian::to_canonical_json;

/// pendingCount <= totalCount invariant on parse_pending_total.
///
/// A vector entry with pendingCount > totalCount is malformed; parse_pending_total
/// omits both fields rather than propagating the invalid pair.
#[test]
fn c6_u16_pending_greater_than_total_omits_both() {
    let entry = serde_json::json!({
        "state": "synchronizing",
        "pendingCount": 15,
        "totalCount": 10
    });
    let status = parse_status(&entry).expect("parse must succeed for synchronizing");
    let json = to_canonical_json(&status);
    assert!(json.get("pendingCount").is_none(), "pendingCount must be absent when it exceeds totalCount");
    assert!(json.get("totalCount").is_none(), "totalCount must be absent when pendingCount violates invariant");
}

/// Unknown state fails closed (parse_status returns None).
///
/// Future/unknown state strings must not be accepted — fail closed per contract.
#[test]
fn c6_u17_unknown_state_fails_closed() {
    let entry = serde_json::json!({ "state": "some-future-state" });
    assert!(
        parse_status(&entry).is_none(),
        "unknown state must return None (fail closed)"
    );
}
