// codechi:test zit
use aria_mcp::{dispatcher::Dispatcher, estate_registry::EstateRegistry};

use super::support::call;

// ---------------------------------------------------------------------------
// Validation — argument refusals
// ---------------------------------------------------------------------------

/// Unknown mode value is refused with a JSONRPC invalid-params error (code -32602).
/// Per ARIA_MCP_INTERFACE.md §16.1: invalid arguments at the v2 decode stage
/// become JSONRPCErrorCode::INVALID_PARAMS, visible at result["error"]["code"].
/// The refusal payload also carries path="$.mode" and a message naming the
/// accepted values, discriminating this refusal from an unrelated -32602.
#[test]
fn unknown_mode_is_refused() {
    let registry = EstateRegistry::new_inmemory();
    let dispatcher = Dispatcher::new(registry, "test", "test", "test", None);

    let result = call(&dispatcher, "moot_reclassify_fdc", serde_json::json!({"mode": "everything"}));
    assert_eq!(result["error"]["code"], serde_json::json!(-32602),
        "unknown mode must be refused with -32602, got: {result}");
    assert_eq!(result["error"]["data"]["path"], serde_json::json!("$.mode"),
        "refusal path must be '$.mode', got: {result}");
    // Wire-compatible with the Swift port: the message must match byte for byte.
    assert_eq!(result["error"]["data"]["message"],
        serde_json::json!("mode must be \"suspectOnly\", \"all\", or \"scorer\"."),
        "refusal message must name accepted values, got: {result}");
}

/// limit = 0 is refused with a JSONRPC invalid-params error (code -32602).
/// The refusal payload carries path="$.limit" and a message naming the accepted range.
#[test]
fn limit_zero_is_refused() {
    let registry = EstateRegistry::new_inmemory();
    let dispatcher = Dispatcher::new(registry, "test", "test", "test", None);

    let result = call(&dispatcher, "moot_reclassify_fdc", serde_json::json!({"limit": 0}));
    assert_eq!(result["error"]["code"], serde_json::json!(-32602),
        "limit 0 must be refused with -32602, got: {result}");
    assert_eq!(result["error"]["data"]["path"], serde_json::json!("$.limit"),
        "refusal path must be '$.limit', got: {result}");
    // Wire-compatible with the Swift port: the message must match byte for byte.
    assert!(result["error"]["data"]["message"] == serde_json::json!("limit must be between 1 and 50000."),
        "refusal message must name the accepted range, got: {result}");
}

/// limit above 50000 is refused with a JSONRPC invalid-params error (code -32602).
/// The refusal payload carries path="$.limit" and a message naming the accepted range.
#[test]
fn limit_above_max_is_refused() {
    let registry = EstateRegistry::new_inmemory();
    let dispatcher = Dispatcher::new(registry, "test", "test", "test", None);

    let result = call(&dispatcher, "moot_reclassify_fdc", serde_json::json!({"limit": 50001}));
    assert_eq!(result["error"]["code"], serde_json::json!(-32602),
        "limit above max must be refused with -32602, got: {result}");
    assert_eq!(result["error"]["data"]["path"], serde_json::json!("$.limit"),
        "refusal path must be '$.limit', got: {result}");
    // Wire-compatible with the Swift port: the message must match byte for byte.
    assert!(result["error"]["data"]["message"] == serde_json::json!("limit must be between 1 and 50000."),
        "refusal message must name the accepted range, got: {result}");
}
