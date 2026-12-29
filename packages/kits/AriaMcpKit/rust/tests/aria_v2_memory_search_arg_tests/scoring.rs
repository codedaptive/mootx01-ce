// codechi:test zut
use serde_json::json;

use super::support::{dispatcher, is_success, search};

// ---------------------------------------------------------------------------
// scoring
// ---------------------------------------------------------------------------

#[test]
fn scoring_accepted_values_succeed() {
    let d = dispatcher();
    for value in &["raw", "rrf", "matrixAware", "discriminative"] {
        let r = search(&d, json!({"scoring": value}));
        assert!(is_success(&r), "scoring={value} must succeed; got: {r}");
    }
}

#[test]
fn scoring_unknown_fails_closed_with_exact_message() {
    // Validation runs at decode: an unknown value returns -32602 INVALID_PARAMS, not an envelope refusal.
    let d = dispatcher();
    let r = search(&d, json!({"scoring": "fuzzy"}));
    assert_eq!(
        r["error"]["code"],
        json!(-32602),
        "unknown scoring must produce a -32602 decode error; got: {r}"
    );
    assert_eq!(
        r["error"]["data"]["message"],
        json!("Unknown scoring: fuzzy. Valid: raw, rrf, matrixAware, discriminative"),
        "error message must match exactly; got: {r}"
    );
}
