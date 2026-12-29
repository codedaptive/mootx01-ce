// codechi:test zut
use serde_json::json;

use super::support::{dispatcher, is_success, search};

// ---------------------------------------------------------------------------
// wing
// ---------------------------------------------------------------------------

#[test]
fn wing_string_is_accepted() {
    let d = dispatcher();
    let r = search(&d, json!({"wing": "Agentic Memory"}));
    assert!(is_success(&r), "wing string must be accepted; got: {r}");
}

#[test]
fn wing_empty_string_is_accepted() {
    let d = dispatcher();
    let r = search(&d, json!({"wing": ""}));
    assert!(is_success(&r), "wing empty string must be accepted; got: {r}");
}
