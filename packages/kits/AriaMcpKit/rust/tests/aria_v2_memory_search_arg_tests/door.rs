// codechi:test zut
use serde_json::json;

use super::support::{dispatcher, is_success, search};

// ---------------------------------------------------------------------------
// door
// ---------------------------------------------------------------------------

#[test]
fn door_accepted_values_succeed() {
    let d = dispatcher();
    // "guess" reads provisioned config (falls back to MatrixAware on empty estate).
    for value in &["guess", "raw", "rrf", "matrixAware", "discriminative"] {
        let r = search(&d, json!({"door": value}));
        assert!(is_success(&r), "door={value} must succeed; got: {r}");
    }
}

#[test]
fn door_unknown_fails_closed_with_exact_message() {
    // Validation runs at decode: an unknown value returns -32602 INVALID_PARAMS, not an envelope refusal.
    let d = dispatcher();
    let r = search(&d, json!({"door": "hedge"}));
    assert_eq!(
        r["error"]["code"],
        json!(-32602),
        "unknown door must produce a -32602 decode error; got: {r}"
    );
    assert_eq!(
        r["error"]["data"]["message"],
        json!("Unknown door: hedge. Valid: guess, raw, rrf, matrixAware, discriminative"),
        "error message must match exactly; got: {r}"
    );
}

#[test]
fn door_thorough_fails_closed() {
    // "thorough" is reserved at the recipe layer but unknown here.
    let d = dispatcher();
    let r = search(&d, json!({"door": "thorough"}));
    assert!(!is_success(&r), "thorough must fail closed at the door boundary");
}
