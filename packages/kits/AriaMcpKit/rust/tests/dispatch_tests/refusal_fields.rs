// codechi:test rit
//! Refusal data fields (allowed values and correction) on bad arguments, and reviewer identity.

use aria_mcp::{
    dispatcher::Dispatcher,
    estate_registry::EstateRegistry,
};
use serving_lib::JSONRPCRequest;

// ── V2 refusal parity tests────────────────────────────────────────
//
// Each test fires one v2 tool — moot_file_memory, moot_update_memory,
// moot_link_memories or moot_review_tunnel — through the full
// Dispatcher::handle path with a bad enum value, and asserts that the v2
// refusal shape rule is met: both data.allowed (non-empty array) and
// data.correction (non-empty string) must be present.  Cross-port equality
// checks pin the allowed list to the shared sorted values.

/// Dispatch moot_file_memory with the supplied arguments and return the
/// serialised response value.  Names the tool for the moot_file_memory parity
/// tests below; call_tool_response carries the dispatcher construction.
fn file_memory_refusal_response(args: serde_json::Value) -> serde_json::Value {
    call_tool_response("moot_file_memory", args)
}

/// moot_file_memory with an unknown sensitivity value must return a -32602
/// error whose data carries both `allowed` (non-empty) and `correction`
/// (non-empty).
#[test]
fn file_memory_bad_sensitivity_carries_both_refusal_fields() {
    let response = file_memory_refusal_response(serde_json::json!({
        "content": "test content",
        "subject": "test subject",
        "location": "test/location",
        "sensitivity": "banana"
    }));

    assert_eq!(
        response["error"]["code"],
        serde_json::json!(-32602),
        "bad sensitivity must yield -32602 INVALID_PARAMS; response: {response:?}"
    );

    let data = &response["error"]["data"];

    let allowed = data["allowed"].as_array()
        .expect("data.allowed must be present and an array");
    assert!(!allowed.is_empty(), "data.allowed must be non-empty; response: {response:?}");

    let correction = data["correction"].as_str()
        .expect("data.correction must be present and a string");
    assert!(!correction.is_empty(), "data.correction must be non-empty; response: {response:?}");

    // The value set is closed and must match exactly across ports.
    assert_eq!(
        data["allowed"],
        serde_json::json!(["elevated", "normal", "restricted", "secret"]),
        "sensitivity allowed must match Swift's sorted emission; response: {response:?}"
    );
}

/// moot_file_memory with an unknown exportability value must return a -32602
/// error whose data carries both `allowed` (non-empty) and `correction`
/// (non-empty).
#[test]
fn file_memory_bad_exportability_carries_both_refusal_fields() {
    let response = file_memory_refusal_response(serde_json::json!({
        "content": "test content",
        "subject": "test subject",
        "location": "test/location",
        "exportability": "banana"
    }));

    assert_eq!(
        response["error"]["code"],
        serde_json::json!(-32602),
        "bad exportability must yield -32602 INVALID_PARAMS; response: {response:?}"
    );

    let data = &response["error"]["data"];

    let allowed = data["allowed"].as_array()
        .expect("data.allowed must be present and an array");
    assert!(!allowed.is_empty(), "data.allowed must be non-empty; response: {response:?}");

    let correction = data["correction"].as_str()
        .expect("data.correction must be present and a string");
    assert!(!correction.is_empty(), "data.correction must be non-empty; response: {response:?}");

    // Cross-port equality gate.
    assert_eq!(
        data["allowed"],
        serde_json::json!(["private", "public"]),
        "exportability allowed must match Swift's sorted emission; response: {response:?}"
    );
}

/// Dispatch the named tool through the full Dispatcher::handle path with the
/// supplied arguments and return the serialised response value.  The single
/// dispatcher construction for every parity test in this block.
fn call_tool_response(tool: &str, args: serde_json::Value) -> serde_json::Value {
    let registry = EstateRegistry::new_inmemory();
    let dispatcher = Dispatcher::new(registry, "aria-mcp-test", "test", "test-serial", None);
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(serde_json::json!({
        "jsonrpc": "2.0", "id": 1,
        "method": "tools/call",
        "params": { "name": tool, "arguments": args }
    })).unwrap())
    .expect("tools/call request must decode");
    serde_json::from_slice::<serde_json::Value>(&dispatcher.handle(&request).encoded())
        .expect("response must serialize")
}

/// moot_update_memory with an unknown mutation value must return a -32602
/// error whose data carries `allowed` equal to the sorted ten-value set and
/// a non-empty `correction`.
#[test]
fn update_memory_bad_mutation_carries_allowed_and_correction() {
    let response = call_tool_response(
        "moot_update_memory",
        serde_json::json!({
            "memory_id": "a1b2c3d4-e5f6-7890-abcd-ef1234567890",
            "mutation": "bogus_mutation"
        }),
    );

    assert_eq!(
        response["error"]["code"],
        serde_json::json!(-32602),
        "bad mutation must yield -32602 INVALID_PARAMS; response: {response:?}"
    );

    let data = &response["error"]["data"];

    let correction = data["correction"].as_str()
        .expect("data.correction must be present and a string");
    assert!(!correction.is_empty(), "data.correction must be non-empty; response: {response:?}");

    // The ten-value set is closed and must be byte-identical across ports.
    assert_eq!(
        data["allowed"],
        serde_json::json!(["accept","confirm","contest","correct_exportability","correct_sensitivity","reject","resolve","revive","set_subject","supersede"]),
        "mutation allowed must match Swift's sorted emission; response: {response:?}"
    );
}

/// moot_link_memories with an unknown relationship value must return a -32602
/// error whose data carries `allowed` equal to the sorted fifteen-value set
/// and a non-empty `correction`.
#[test]
fn link_memories_bad_relationship_carries_allowed_and_correction() {
    let response = call_tool_response(
        "moot_link_memories",
        serde_json::json!({
            "from_id": "a1b2c3d4-e5f6-7890-abcd-ef1234567890",
            "to_id":   "b2c3d4e5-f6a7-8901-bcde-f01234567891",
            "relationship": "bogus_relationship"
        }),
    );

    assert_eq!(
        response["error"]["code"],
        serde_json::json!(-32602),
        "bad relationship must yield -32602 INVALID_PARAMS; response: {response:?}"
    );

    let data = &response["error"]["data"];

    let correction = data["correction"].as_str()
        .expect("data.correction must be present and a string");
    assert!(!correction.is_empty(), "data.correction must be non-empty; response: {response:?}");

    // Cross-port value equality: fifteen-value set, sorted, must be byte-identical
    // across ports.
    assert_eq!(
        data["allowed"],
        serde_json::json!(["blocks","contradicts","covers","derives_from","elaborates","exemplifies","extends","precedes","references","refines","relates","responds_to","supersedes","supports","validates"]),
        "relationship allowed must match Swift's sorted emission; response: {response:?}"
    );
}

/// moot_review_tunnel with the retired reviewed_by argument must return a
/// -32602 unknown-argument error naming the live request keys.
#[test]
fn review_tunnel_rejects_caller_supplied_reviewer_identity() {
    let response = call_tool_response(
        "moot_review_tunnel",
        serde_json::json!({
            "tunnel_id":   "a1b2c3d4-e5f6-7890-abcd-ef1234567890",
            "decision":    "accept",
            "reviewed_by": "model"
        }),
    );

    assert_eq!(
        response["error"]["code"],
        serde_json::json!(-32602),
        "reviewed_by must yield -32602 INVALID_PARAMS; response: {response:?}"
    );

    let data = &response["error"]["data"];

    let correction = data["correction"].as_str()
        .expect("data.correction must be present and a string");
    assert!(!correction.is_empty(), "data.correction must be non-empty; response: {response:?}");

    // Cross-port value equality: the strict decoder reports the live key set.
    assert_eq!(
        data["allowed"],
        serde_json::json!(["decision", "estate_id", "note", "tunnel_id"]),
        "reviewed_by allowed must match Swift's sorted emission; response: {response:?}"
    );
}

/// moot_file_memory with an unknown content-kind value must return a -32602
/// error whose data carries both `allowed` (non-empty) and `correction`
/// (non-empty), and whose `allowed` is exactly the six catalog-declared
/// content-kind values in sorted order.
///
/// Both catalogs declare these six values and no others; a value outside them
/// is not a v2 content kind.
#[test]
fn file_memory_bad_kind_carries_both_refusal_fields() {
    let response = file_memory_refusal_response(serde_json::json!({
        "content": "test content",
        "subject": "test subject",
        "location": "test/location",
        "kind": "banana"
    }));

    assert_eq!(
        response["error"]["code"],
        serde_json::json!(-32602),
        "bad kind must yield -32602 INVALID_PARAMS; response: {response:?}"
    );

    let data = &response["error"]["data"];

    let allowed = data["allowed"].as_array()
        .expect("data.allowed must be present and an array");
    assert!(!allowed.is_empty(), "data.allowed must be non-empty; response: {response:?}");

    let correction = data["correction"].as_str()
        .expect("data.correction must be present and a string");
    assert!(!correction.is_empty(), "data.correction must be non-empty; response: {response:?}");

    // The six catalog-declared values, sorted at emission. Both ports assert this
    // literal, so any addition or removal must update both gates in the same change.
    assert_eq!(
        data["allowed"],
        serde_json::json!(["code", "image_caption", "list", "prose", "structured_json", "transcript"]),
        "kind allowed must contain exactly the six catalog-declared content-kind values (sorted); response: {response:?}"
    );
}
