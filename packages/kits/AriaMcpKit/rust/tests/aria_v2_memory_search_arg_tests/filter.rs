// codechi:test zut
use serde_json::json;

use super::support::{dispatcher, is_success, search};

// ---------------------------------------------------------------------------
// filter
// ---------------------------------------------------------------------------

#[test]
fn filter_accepted_values_succeed() {
    let d = dispatcher();
    for value in &["unconfirmed", "userConfirmed", "exportable", "contained", "pinned"] {
        let r = search(&d, json!({"filter": value}));
        assert!(is_success(&r), "filter={value} must succeed; got: {r}");
    }
}

#[test]
fn filter_unknown_fails_closed_with_exact_message() {
    // Validation runs at decode: an unknown value is a -32602 INVALID_PARAMS
    // error, not a success-shaped refusal envelope.
    let d = dispatcher();
    let r = search(&d, json!({"filter": "bogusFilter"}));
    assert_eq!(
        r["error"]["code"],
        json!(-32602),
        "unknown filter must produce a -32602 decode error; got: {r}"
    );
    assert_eq!(
        r["error"]["data"]["message"],
        json!("Unknown filter: bogusFilter. Valid: unconfirmed, userConfirmed, exportable, contained, pinned"),
        "error message must match exactly; got: {r}"
    );
}
