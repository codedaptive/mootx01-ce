// codechi:test zit
use aria_mcp::{dispatcher::Dispatcher, estate_registry::EstateRegistry};
use serde_json::json;

use super::support::{call, dispatcher, is_success, search};

// ---------------------------------------------------------------------------
// explain — must be a boolean; string is a decode error
// ---------------------------------------------------------------------------

#[test]
fn explain_boolean_is_accepted() {
    let d = dispatcher();
    let r = search(&d, json!({"explain": false}));
    assert!(is_success(&r), "explain:false must be accepted; got: {r}");
    let r = search(&d, json!({"explain": true}));
    assert!(is_success(&r), "explain:true must be accepted; got: {r}");
}

#[test]
fn explain_string_is_a_decode_error() {
    // The catalog declares explain as boolean; passing a string is -32602.
    let d = dispatcher();
    let r = call(&d, "moot_memory_search", json!({"query": "test", "explain": "yes"}));
    assert_eq!(
        r["error"]["code"],
        json!(-32602),
        "explain string must produce a -32602 decode error; got: {r}"
    );
}

// ---------------------------------------------------------------------------
// explain gate: discrimination line appears iff explain:true is passed
// ---------------------------------------------------------------------------

/// With explain:true and a populated estate that produces a non-trivial score
/// distribution, the moot_memory_search compact text MUST contain a
/// "discrimination:" line. Three closely-related memories produce a low or
/// medium signal — both are emitted in v2 compact text.
///
/// Both filing and searching go through the v2 Dispatcher — file_memory is a
/// v2 tool and the same Dispatcher handles both calls.
#[test]
fn explain_true_appends_discrimination_line() {
    let registry = EstateRegistry::new_inmemory();
    let disp = Dispatcher::new(registry, "test", "test", "test", None);

    // Three closely-related memories to produce a non-trivial score spread.
    for suffix in &["alpha", "beta", "gamma"] {
        let subject = format!("discrimination-gate-test content {suffix}");
        let r = call(&disp, "moot_file_memory", json!({
            "content": subject.as_str(),
            "subject": subject.as_str(),
            "location": "lab",
            "impatient": true
        }));
        assert!(is_success(&r), "file_memory must succeed; got: {r:?}");
    }

    let r = call(&disp, "moot_memory_search", json!({
        "query": "discrimination-gate-test",
        "explain": true
    }));
    assert!(is_success(&r), "explain:true must succeed; got: {r:?}");
    let text = r["result"]["content"][0]["text"].as_str().unwrap_or("");
    assert!(
        text.contains("discrimination:"),
        "explain:true must append a discrimination line; got: {text}"
    );
}

/// Without explain, the moot_memory_search compact text must NOT contain a
/// "discrimination:" line — the gate is strictly opt-in.
#[test]
fn omitted_explain_suppresses_discrimination_line() {
    let registry = EstateRegistry::new_inmemory();
    let disp = Dispatcher::new(registry, "test", "test", "test", None);

    for suffix in &["alpha", "beta", "gamma"] {
        let subject = format!("discrimination-gate-test content {suffix}");
        let r = call(&disp, "moot_file_memory", json!({
            "content": subject.as_str(),
            "subject": subject.as_str(),
            "location": "lab",
            "impatient": true
        }));
        assert!(is_success(&r), "file_memory must succeed; got: {r:?}");
    }

    let r = call(&disp, "moot_memory_search", json!({"query": "discrimination-gate-test"}));
    assert!(is_success(&r), "omitted explain must succeed; got: {r:?}");
    let text = r["result"]["content"][0]["text"].as_str().unwrap_or("");
    assert!(
        !text.contains("discrimination:"),
        "omitted explain must suppress the discrimination line; got: {text}"
    );
}
