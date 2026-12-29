// codechi:test zut
use serde_json::json;

use super::support::{dispatcher, is_success, search};

// ---------------------------------------------------------------------------
// ordering
// ---------------------------------------------------------------------------

#[test]
fn ordering_accepted_values_succeed() {
    let d = dispatcher();
    for value in &["byEventTimeDesc", "byEventTimeAsc", "byRoomAsc", "byRelevanceDesc"] {
        let r = search(&d, json!({"ordering": value}));
        assert!(is_success(&r), "ordering={value} must succeed; got: {r}");
    }
}

#[test]
fn ordering_unknown_fails_closed_with_exact_message() {
    // Validation runs at decode: an unknown value returns -32602 INVALID_PARAMS, not an envelope refusal.
    let d = dispatcher();
    let r = search(&d, json!({"ordering": "newest"}));
    assert_eq!(
        r["error"]["code"],
        json!(-32602),
        "unknown ordering must produce a -32602 decode error; got: {r}"
    );
    assert_eq!(
        r["error"]["data"]["message"],
        json!("Unknown ordering: newest. Valid: byEventTimeDesc, byEventTimeAsc, byRoomAsc, byRelevanceDesc"),
        "error message must match exactly; got: {r}"
    );
}
