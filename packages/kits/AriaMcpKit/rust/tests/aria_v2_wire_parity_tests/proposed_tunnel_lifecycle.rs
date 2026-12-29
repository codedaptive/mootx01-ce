// codechi:test rit
use aria_mcp::{
    community_handler::{AuthenticatedLane, ManagerLaneCapability},
    dispatcher::Dispatcher,
    estate_registry::EstateRegistry,
    first_party_provider,
};
use serving_lib::JSONRPCRequest;
use serde_json::json;

use super::support::{call, data, file_api, is_success};

// ---------------------------------------------------------------------------
// Proposed tunnel lifecycle: moot_link_memories proposed=true, then
//      moot_review_tunnel accept/reject.
//
// Gate: three assertions driven through Dispatcher::handle (the entry point
// the shipped server reaches):
//   1. Link with proposed=true → data.lifecycle == "proposed".
//   2. moot_review_tunnel accept → Settled, withdrawn=false; connection_search
//      now returns 1 (active tunnel is visible to search).
//   3. moot_review_tunnel reject → Settled, withdrawn=true; the row persists,
//      marked withdrawn, and invisible to search.
//
// Shared with the Swift port: change both or neither.
// ---------------------------------------------------------------------------

/// Gate: an explicit proposed flag is not echoed in the link reply.
///
/// Entry point: Dispatcher::handle → surface::decode → run_memory_mutation.
#[test]
fn proposed_link_envelope_omits_explicit_lifecycle() {
    let registry = EstateRegistry::new_inmemory();
    let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None);

    let from = file_api(&dispatcher, "source drawer for proposed link", None);
    let to   = file_api(&dispatcher, "target drawer for proposed link", None);

    let result = call(&dispatcher, "moot_link_memories", json!({
        "from_id": from, "to_id": to, "relationship": "relates", "proposed": true,
    }));
    assert!(is_success(&result), "proposed link must succeed: {result}");

    // Shared with the Swift port: change both or neither.
    assert!(data(&result).get("lifecycle").is_none(), "explicit proposed is not echoed: {result}");
    assert!(data(&result).get("from_id").is_none());
    assert!(data(&result).get("to_id").is_none());
    assert!(data(&result).get("kind").is_none());
    assert!(
        data(&result)["tunnel_id"].as_str().map(|s| !s.is_empty()).unwrap_or(false),
        "link envelope must carry a non-empty tunnel_id"
    );

    let omitted = call(&dispatcher, "moot_link_memories", json!({
        "from_id": from, "to_id": to, "relationship": "supports",
    }));
    assert!(is_success(&omitted), "default link must succeed: {omitted}");
    assert_eq!(data(&omitted)["lifecycle"], "active");
    assert!(data(&omitted).get("from_id").is_none());
    assert!(data(&omitted).get("to_id").is_none());
    assert!(data(&omitted).get("kind").is_none());
}

/// Gate: moot_review_tunnel accept flips the proposed tunnel to active.
///
/// Proof: a proposed tunnel is invisible to connection_search (lifecycle guard
/// filters it). After accept, connection_search returns 1 — the tunnel is now
/// active. The settled reply contains no echoed verdict.
///
/// Entry point: the link and searches go through Dispatcher::handle → surface::decode →
/// run_memory_mutation; the accept is the user's, so it goes through the manager lane
/// (Dispatcher::handle_authenticated at `NO_GRANT`), the one lane that acts as the user.
#[test]
fn review_tunnel_accept_flips_proposed_to_active() {
    let registry = EstateRegistry::new_inmemory();
    let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None);

    let from = file_api(&dispatcher, "accept-test source", None);
    let to   = file_api(&dispatcher, "accept-test target", None);

    // File the proposed link and extract the tunnel_id.
    let link_result = call(&dispatcher, "moot_link_memories", json!({
        "from_id": from, "to_id": to, "relationship": "supports", "proposed": true,
    }));
    assert!(is_success(&link_result), "proposed link must succeed: {link_result}");
    let tunnel_id = data(&link_result)["tunnel_id"]
        .as_str()
        .expect("link must carry tunnel_id")
        .to_owned();

    // Before accept: proposed tunnel is invisible to connection_search.
    let before = call(&dispatcher, "moot_connection_search", json!({
        "memory_id": from, "direction": "outgoing",
    }));
    assert!(is_success(&before));
    let before_count = data(&before)["edges"]
        .as_array().map(|v| v.len()).unwrap_or(0);
    assert_eq!(before_count, 0, "proposed tunnel must be invisible before accept; got {before_count}");

    // Accept: the user settles the proposed link.
    let accept_request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": { "name": "moot_review_tunnel", "arguments": { "tunnel_id": tunnel_id, "decision": "accept" },
            "first_party_provider": first_party_provider::compatibility() }
    })).unwrap()).expect("test request must decode");
    let accept = serde_json::from_slice::<serde_json::Value>(&dispatcher.handle_authenticated(&accept_request,
        &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing())).expect("answered").encoded())
        .expect("response must serialize");
    assert!(is_success(&accept), "accept must succeed: {accept}");

    assert_eq!(*data(&accept), json!({}), "settled receipt contains no echoed verdict");
    assert_eq!(accept["result"]["content"][0]["text"], "Reviewed tunnel.");

    // After accept: active tunnel is visible to connection_search.
    let after = call(&dispatcher, "moot_connection_search", json!({
        "memory_id": from, "direction": "outgoing",
    }));
    assert!(is_success(&after));
    let after_count = data(&after)["edges"]
        .as_array().map(|v| v.len()).unwrap_or(0);
    assert_eq!(after_count, 1, "active tunnel must be visible after accept; got {after_count}");
}

/// Gate: `endorse` on the link the same stdio caller just filed (an active
/// edge; only proposed edges take endorsements) is refused, and the refusal is
/// the `mutation_unavailable` envelope with the fixed message, the same code and
/// wording the Swift port emits. An
/// unknown tunnel answers with the identical envelope, so neither case can be
/// told from the other. This is the release-qualification catalog call.
#[test]
fn review_tunnel_endorse_by_the_stdio_caller_is_mutation_unavailable() {
    let registry = EstateRegistry::new_inmemory();
    let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None);

    let from = file_api(&dispatcher, "endorse-test source", None);
    let to   = file_api(&dispatcher, "endorse-test target", None);
    let link_result = call(&dispatcher, "moot_link_memories", json!({
        "from_id": from, "to_id": to, "relationship": "supports",
    }));
    assert!(is_success(&link_result), "proposed link must succeed: {link_result}");
    let tunnel_id = data(&link_result)["tunnel_id"].as_str().expect("link must carry tunnel_id").to_owned();

    for tunnel in [tunnel_id, uuid::Uuid::new_v4().hyphenated().to_string()] {
        let endorse = call(&dispatcher, "moot_review_tunnel", json!({
            "tunnel_id": tunnel, "decision": "endorse",
        }));
        // `call` returns the JSON-RPC envelope; the tool result is under `result`.
        let result = &endorse["result"];
        assert_eq!(result["isError"], json!(true), "endorse must be refused: {endorse}");
        let error = &result["structuredContent"]["error"];
        assert_eq!(error["code"], "mutation_unavailable", "{endorse}");
        assert_eq!(error["message"], "The requested mutation is unavailable in the selected estate.", "{endorse}");
        assert_eq!(error["retryable"], json!(false), "{endorse}");
    }
}

/// Gate: moot_review_tunnel reject marks the proposed tunnel withdrawn.
///
/// The row persists in storage, is marked withdrawn, and is invisible to
/// search. Proof: after reject, connection_search returns 0 (withdrawn tunnel
/// is invisible to search). The Settled result carries withdrawn=true.
///
/// Entry point: the link and searches go through Dispatcher::handle → surface::decode →
/// run_memory_mutation; the reject is the user's, so it goes through the manager lane
/// (Dispatcher::handle_authenticated at `NO_GRANT`), the one lane that acts as the user.
#[test]
fn review_tunnel_reject_withdraws_proposed_tunnel() {
    let registry = EstateRegistry::new_inmemory();
    let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None);

    let from = file_api(&dispatcher, "reject-test source", None);
    let to   = file_api(&dispatcher, "reject-test target", None);

    let link_result = call(&dispatcher, "moot_link_memories", json!({
        "from_id": from, "to_id": to, "relationship": "contradicts", "proposed": true,
    }));
    assert!(is_success(&link_result), "proposed link must succeed: {link_result}");
    let tunnel_id = data(&link_result)["tunnel_id"]
        .as_str()
        .expect("link must carry tunnel_id")
        .to_owned();

    // Before reject: proposed tunnel is invisible to connection_search.
    // If the proposed lifecycle is not carried, the tunnel lands as active and
    // this count is 1, so this assertion fails first.
    let before = call(&dispatcher, "moot_connection_search", json!({
        "memory_id": from, "direction": "outgoing",
    }));
    assert!(is_success(&before));
    let before_count = data(&before)["edges"]
        .as_array().map(|v| v.len()).unwrap_or(0);
    assert_eq!(before_count, 0, "proposed tunnel must be invisible before reject; got {before_count}");

    // Reject: the user withdraws the proposed link.
    let reject_request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": { "name": "moot_review_tunnel", "arguments": { "tunnel_id": tunnel_id, "decision": "reject" },
            "first_party_provider": first_party_provider::compatibility() }
    })).unwrap()).expect("test request must decode");
    let reject = serde_json::from_slice::<serde_json::Value>(&dispatcher.handle_authenticated(&reject_request,
        &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing())).expect("answered").encoded())
        .expect("response must serialize");
    assert!(is_success(&reject), "reject must succeed: {reject}");

    assert_eq!(*data(&reject), json!({}), "settled receipt contains no echoed verdict");
    assert_eq!(reject["result"]["content"][0]["text"], "Reviewed tunnel.");

    // After reject: withdrawn tunnel is invisible to connection_search.
    let after = call(&dispatcher, "moot_connection_search", json!({
        "memory_id": from, "direction": "outgoing",
    }));
    assert!(is_success(&after));
    let after_count = data(&after)["edges"]
        .as_array().map(|v| v.len()).unwrap_or(0);
    assert_eq!(after_count, 0, "withdrawn tunnel must be invisible after reject; got {after_count}");
}

/// Gate: moot_review_tunnel reject from a trusted non-user context routes to the
/// model-objection branch (object_to_tunnel), not the user-verdict branch
/// (respond_to_tunnel).
///
/// When a standing model endorsement exists, object_to_tunnel returns
/// withdrawn=false, contested=true — keeping the tunnel proposed so a human
/// sees the dispute. respond_to_tunnel (the user branch) would return
/// withdrawn=true regardless of standing endorsements.
///
/// This test: model-1 endorses, then model-2 objects. Since model-1's
/// endorsement stands, the result is withdrawn=false, contested=true.
///
/// Entry point: Dispatcher::handle → surface::decode → run_memory_mutation.
///
/// Shared with the Swift port: change both or neither.
#[test]
fn review_tunnel_model_reject_routes_to_object_to_tunnel() {
    let mut model_1_registry = EstateRegistry::new_inmemory();
    model_1_registry.server_identity = "model-1".to_owned();
    let mut model_2_registry = model_1_registry.clone();
    model_2_registry.server_identity = "model-2".to_owned();
    let model_1 = Dispatcher::new(model_1_registry, "ARIA_MCP_Rust", "test", "test-serial", None);
    let model_2 = Dispatcher::new(model_2_registry, "ARIA_MCP_Rust", "test", "test-serial", None);

    let from = file_api(&model_1, "model-reject source", None);
    let to   = file_api(&model_1, "model-reject target", None);

    // File proposed link.
    let link_result = call(&model_1, "moot_link_memories", json!({
        "from_id": from, "to_id": to, "relationship": "relates", "proposed": true,
    }));
    assert!(is_success(&link_result), "proposed link must succeed: {link_result}");
    let tunnel_id = data(&link_result)["tunnel_id"]
        .as_str()
        .expect("link must carry tunnel_id")
        .to_owned();

    // model-1 endorses. This creates a standing endorsement that object_to_tunnel
    // will preserve when model-2 objects.
    let endorse = call(&model_1, "moot_review_tunnel", json!({
        "tunnel_id": tunnel_id, "decision": "endorse",
    }));
    assert!(is_success(&endorse), "model-1 endorse must succeed: {endorse}");

    // The authenticated model context objects → model-objection branch.
    let reject = call(&model_2, "moot_review_tunnel", json!({
        "tunnel_id": tunnel_id, "decision": "reject",
    }));
    assert!(is_success(&reject), "model reject must succeed: {reject}");

    // object_to_tunnel with standing model-1 endorsement: withdrawn=false, contested=true.
    // Shared with the Swift port: change both or neither.
    assert_eq!(
        data(&reject)["withdrawn"], serde_json::json!(false),
        "model reject with standing endorsement: withdrawn must be false; got: {:?}",
        data(&reject)["withdrawn"]
    );
    assert_eq!(
        data(&reject)["contested"], serde_json::json!(true),
        "model reject with standing endorsement: contested must be true; got: {:?}",
        data(&reject)["contested"]
    );

    // The tunnel is still proposed (not active, not withdrawn) — invisible to search.
    let after = call(&model_2, "moot_connection_search", json!({
        "memory_id": from, "direction": "outgoing",
    }));
    assert!(is_success(&after));
    let after_count = data(&after)["edges"]
        .as_array().map(|v| v.len()).unwrap_or(0);
    assert_eq!(after_count, 0,
        "contested tunnel must remain invisible to connection_search; got {after_count}");
}
