// codechi:test rit
//! moot_dream associates argument values.

use aria_mcp::{
    dispatcher::Dispatcher,
    estate_registry::EstateRegistry,
};
use serving_lib::JSONRPCRequest;

// ---------------------------------------------------------------------------
// Dream associate step. Registry estates are fully wired
// (provisioned hint drawers + vector store), so the default and "all"
// modes REALLY sweep: the report line appears with live counts, and
// "off" suppresses the step entirely.
// ---------------------------------------------------------------------------

/// `associates` with an unknown value is refused at decode time and the shipped
/// refusal is asserted through `Dispatcher::handle` — the live server route.
///
/// Entry point: `Dispatcher::handle`, so the assertion covers the refusal the
/// running server returns.
///
/// Observable: diary-entry count (strongest available).  A completed dream cycle
/// always writes at least one diary entry; a refused call writes none.  Tunnel count
/// alone is weaker because an empty estate writes zero tunnels on both a refused
/// call and a successful call with associates="all" (no proximity pairs to link).
/// Diary-entry count distinguishes "refused before any work" from "completed but
/// wrote no tunnels".
///
/// Mutation gate: neutering the guard in `v2/dream.rs` lets "banana" reach the
/// execution branch, a dream cycle completes, and the diary-entry count changes —
/// failing the count assertion.
#[test]
fn dream_associates_rejects_unknown_value() {
    let registry = EstateRegistry::new_inmemory();
    // Clone the DrawerStore Arc before moving registry into Dispatcher so we can
    // observe diary-entry count before and after the refused call without needing
    // EstateRegistry to implement Clone.  Arc::clone is a reference-count increment;
    // the store is the same allocation the Dispatcher's coordinator holds.
    let store = std::sync::Arc::clone(&registry.default.store);

    // Diary-entry count before the refused call.
    // Chosen as the observable because a completed dream cycle always writes at
    // least one diary entry, so "refused before any work" is cleanly distinguishable
    // from "completed but wrote no tunnels" (tunnel count stays 0 in both cases on
    // an empty estate).
    let diary_before = store.all_diary_entries().expect("all_diary_entries before").len();

    let dispatcher = Dispatcher::new(registry, "aria-mcp-test", "test", "test-serial", None);

    // "banana" is not a valid associates value.  The response must carry a
    // top-level "error" with code -32602 and data.path == "associates".
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(serde_json::json!({
        "jsonrpc": "2.0", "id": 1,
        "method": "tools/call",
        "params": { "name": "moot_dream", "arguments": { "associates": "banana" } }
    })).unwrap())
    .expect("tools/call request must decode");
    let response = serde_json::from_slice::<serde_json::Value>(&dispatcher.handle(&request).encoded())
        .expect("response must serialize");

    // Diary-entry count after the refused call — must not have moved.
    let diary_after = store.all_diary_entries().expect("all_diary_entries after").len();

    // Assert refusal shape from the shipped path.
    assert_eq!(
        response["error"]["code"],
        serde_json::json!(-32602),
        "associates='banana' must yield -32602 INVALID_PARAMS via Dispatcher::handle; response: {response:?}"
    );
    assert_eq!(
        response["error"]["data"]["path"],
        serde_json::json!("$.associates"),
        "error data.path must be '$.associates'; response: {response:?}"
    );

    // Parity gate: the allowed list is a wire contract, sorted alphabetically in both ports.
    assert_eq!(
        response["error"]["data"]["allowed"],
        serde_json::json!(["all", "off", "recent"]),
        "error data.allowed must be [\"all\", \"off\", \"recent\"] (sorted); response: {response:?}"
    );

    // No execution ran — no diary entry was written.
    assert_eq!(
        diary_before,
        diary_after,
        "diary-entry count must not change when associates is refused; before={diary_before} after={diary_after}"
    );
}

/// Uppercase "OFF" is accepted for `associates` and behaves identically to
/// lowercase "off" — the `.to_lowercase()` normalisation in `V2DreamRequest::decode`
/// runs before the enum check, so "OFF" → "off" → accepted.
///
/// Mutation gate: moving `.to_lowercase()` to after the enum check (or removing it)
/// makes "OFF" fail validation with a -32602 error.
#[test]
fn dream_associates_uppercase_off_is_accepted() {
    let registry = EstateRegistry::new_inmemory();
    let dispatcher = Dispatcher::new(registry, "aria-mcp-test", "test", "test-serial", None);

    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(serde_json::json!({
        "jsonrpc": "2.0", "id": 1,
        "method": "tools/call",
        "params": {
            "name": "moot_dream",
            "arguments": { "associates": "OFF" }
        }
    })).unwrap())
    .expect("tools/call request must decode");
    let response = serde_json::from_slice::<serde_json::Value>(&dispatcher.handle(&request).encoded())
        .expect("response must serialize");

    // "OFF" must not produce a protocol-level error.
    assert!(
        response.get("error").is_none(),
        "associates='OFF' must not produce a protocol error; response: {response:?}"
    );
    // "off" skips the sweep; isError must be false.
    assert_eq!(
        response["result"]["isError"],
        serde_json::json!(false),
        "associates='OFF' must succeed (isError:false); response: {response:?}"
    );
}

/// Uppercase "RECENT" must be accepted for `associates` and behave identically
/// to lowercase "recent" — the association sweep runs and `associationsWritten`
/// appears in the result.
///
/// Mutation gate: moving `.to_lowercase()` to after the enum check makes "RECENT"
/// fail validation with -32602.
#[test]
fn dream_associates_uppercase_recent_is_accepted() {
    let registry = EstateRegistry::new_inmemory();
    let dispatcher = Dispatcher::new(registry, "aria-mcp-test", "test", "test-serial", None);

    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(serde_json::json!({
        "jsonrpc": "2.0", "id": 1,
        "method": "tools/call",
        "params": {
            "name": "moot_dream",
            "arguments": { "associates": "RECENT" }
        }
    })).unwrap())
    .expect("tools/call request must decode");
    let response = serde_json::from_slice::<serde_json::Value>(&dispatcher.handle(&request).encoded())
        .expect("response must serialize");

    // "RECENT" must not produce a protocol-level error.
    assert!(
        response.get("error").is_none(),
        "associates='RECENT' must not produce a protocol error; response: {response:?}"
    );
    // "recent" runs the default sweep; isError must be false.
    assert_eq!(
        response["result"]["isError"],
        serde_json::json!(false),
        "associates='RECENT' must succeed (isError:false); response: {response:?}"
    );
}
