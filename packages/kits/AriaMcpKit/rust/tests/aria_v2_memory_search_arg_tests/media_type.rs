// codechi:test zut
use serde_json::json;

use super::support::{dispatcher, is_success, search};

// ---------------------------------------------------------------------------
// media_type
// ---------------------------------------------------------------------------

#[test]
fn media_type_accepted_values_succeed() {
    let d = dispatcher();
    for value in &["voice", "image"] {
        let r = search(&d, json!({"media_type": value}));
        assert!(is_success(&r), "media_type={value} must succeed; got: {r}");
    }
}

#[test]
fn media_type_unknown_fails_closed_with_exact_message() {
    // Validation runs at decode: an unknown value returns -32602 INVALID_PARAMS, not an envelope refusal.
    let d = dispatcher();
    let r = search(&d, json!({"media_type": "video"}));
    assert_eq!(
        r["error"]["code"],
        json!(-32602),
        "unknown media_type must produce a -32602 decode error; got: {r}"
    );
    assert_eq!(
        r["error"]["data"]["message"],
        json!("Unknown media_type: video. Valid: voice, image"),
        "error message must match exactly; got: {r}"
    );
}
