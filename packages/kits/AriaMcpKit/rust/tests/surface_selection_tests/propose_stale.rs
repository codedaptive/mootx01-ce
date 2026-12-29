// codechi:test rit
//! Propose through `tools/call`: a stale analysis files nothing, and a withdrawn
//! pair answers settled.

use std::sync::Arc;

use aria_mcp::dispatcher::Dispatcher;

use super::contradictions_support::{
    analysis_ref_of, call, candidate_pairs, conflicting_claims_registry, hunt_candidate_ids, hunt_through_tools_call,
    propose_through_tools_call, tunnel_endpoints, PROPOSE_PINNED_ISO,
};
use super::support::{assert_conforms, assert_propose_data, released_output_schema, HUNT_EXPIRES_AT};

/// The endpoint edit's instant, in epoch milliseconds: after the hunt's pinned
/// instant (`PROPOSE_PINNED_ISO`, 1_700_000_000_999) and before the proposal
/// one bench step later, so the edit lands between the two.
const ENDPOINT_EDIT_AT_MS: i64 = 1_700_000_001_000;

#[test]
fn propose_stale_after_endpoint_edit_through_tools_call() {
    use locus_kit::{frames::MutationKind, tunnel_operational::TunnelKind};
    use std::collections::BTreeSet;

    if crate::reexec::run_in_child() {
        return;
    }
    std::env::set_var("MOOT_BENCH_EPOCH_NOW", PROPOSE_PINNED_ISO);

    let registry = conflicting_claims_registry();
    let coordinator = Arc::clone(&registry.default.coord);
    let handle = registry.default.handle;
    let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None);
    let hunt = hunt_through_tools_call(&dispatcher);
    let analysis_ref = analysis_ref_of(&hunt);
    let ids = hunt_candidate_ids(&hunt);
    let candidates = hunt["candidates"].as_array().expect("hunt candidates");
    let pair = |candidate: &serde_json::Value| -> BTreeSet<String> {
        ["source", "target"].into_iter().map(|endpoint| {
            candidate[endpoint]["memory_id"].as_str().expect("endpoint memory id").to_owned()
        }).collect()
    };
    let first = pair(&candidates[0]);
    let second = pair(&candidates[1]);
    let edited = second.difference(&first).next().expect("second pair has a distinct endpoint");
    coordinator.lock().expect("coordinator lock").mutate_at(
        &handle, edited, MutationKind::SetSubject("Changed after the hunt".into()), None, ENDPOINT_EDIT_AT_MS,
    ).expect("edit second candidate endpoint");

    let response = call(&dispatcher, "moot_propose_contradictions", serde_json::json!({
        "analysis_ref": analysis_ref, "candidate_ids": [&ids[0], &ids[1]],
    }));
    assert_eq!(response["result"]["isError"], true, "{response}");
    assert_eq!(response["result"]["structuredContent"]["error"], serde_json::json!({
        "code": "proposal_stale",
        "message": "the contradiction analysis is stale; run the hunt again",
        "retryable": true
    }));

    let tunnels = coordinator.lock().expect("coordinator lock").all_tunnels(&handle).expect("read tunnels");
    let filed: Vec<BTreeSet<String>> = tunnels.iter().filter(|tunnel| tunnel.kind == TunnelKind::Contradicts)
        .map(|tunnel| BTreeSet::from([
            tunnel.source_drawer_id.clone().expect("source drawer"),
            tunnel.target_drawer_id.clone().expect("target drawer"),
        ])).collect();
    // A stale selection must leave the entire batch unfiled.
    assert_eq!(filed.iter().filter(|pair| **pair == first).count(), 0, "first candidate was not filed: {filed:?}");
    assert_eq!(filed.iter().filter(|pair| **pair == second).count(), 0, "stale candidate was not filed: {filed:?}");
}

/// A stale first candidate refuses the proposal without filing either selected pair.
#[test]
fn propose_first_stale_halts_before_later_candidates_through_tools_call() {
    use locus_kit::{frames::MutationKind, tunnel_operational::TunnelKind};
    use std::collections::BTreeSet;

    if crate::reexec::run_in_child() {
        return;
    }
    std::env::set_var("MOOT_BENCH_EPOCH_NOW", PROPOSE_PINNED_ISO);

    let registry = conflicting_claims_registry();
    let coordinator = Arc::clone(&registry.default.coord);
    let handle = registry.default.handle;
    let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None);
    let hunt = hunt_through_tools_call(&dispatcher);
    let analysis_ref = analysis_ref_of(&hunt);
    let ids = hunt_candidate_ids(&hunt);
    let candidates = hunt["candidates"].as_array().expect("hunt candidates");
    let pair = |candidate: &serde_json::Value| -> BTreeSet<String> {
        ["source", "target"].into_iter().map(|endpoint| {
            candidate[endpoint]["memory_id"].as_str().expect("endpoint memory id").to_owned()
        }).collect()
    };
    let first = pair(&candidates[0]);
    let second = pair(&candidates[1]);
    let edited = first.difference(&second).next().expect("first pair has a distinct endpoint");
    coordinator.lock().expect("coordinator lock").mutate_at(
        &handle, edited, MutationKind::SetSubject("Changed after the hunt".into()), None, ENDPOINT_EDIT_AT_MS,
    ).expect("edit first candidate endpoint");

    let response = call(&dispatcher, "moot_propose_contradictions", serde_json::json!({
        "analysis_ref": analysis_ref, "candidate_ids": [&ids[0], &ids[1]],
    }));
    assert_eq!(response["result"]["isError"], true, "{response}");
    assert_eq!(response["result"]["structuredContent"]["error"], serde_json::json!({
        "code": "proposal_stale",
        "message": "the contradiction analysis is stale; run the hunt again",
        "retryable": true
    }));

    let tunnels = coordinator.lock().expect("coordinator lock").all_tunnels(&handle).expect("read tunnels");
    let filed: Vec<BTreeSet<String>> = tunnels.iter().filter(|tunnel| tunnel.kind == TunnelKind::Contradicts)
        .map(|tunnel| BTreeSet::from([
            tunnel.source_drawer_id.clone().expect("source drawer"),
            tunnel.target_drawer_id.clone().expect("target drawer"),
        ])).collect();
    assert_eq!(filed.iter().filter(|pair| **pair == first).count(), 0, "stale candidate was not filed: {filed:?}");
    assert_eq!(filed.iter().filter(|pair| **pair == second).count(), 0, "later candidate was not filed: {filed:?}");
}

/// A user reject withdraws the first filed proposal permanently. The reject goes
/// through the manager lane at `NO_GRANT`, which runs it as the user, so it is a
/// user verdict, whose reply is `{}`. The request names the hunt's second and first candidates,
/// so the withdrawn pair is row 0. Proposing the same selection again answers
/// `settled` for row 0, with only `status`, and `existing` for row 1 with its
/// unchanged `tunnel_id`. Twin of Swift `proposeSettledAfterWithdrawalThroughToolsCall`.
/// Runs in a fresh process because the bench clock reads `MOOT_BENCH_EPOCH_NOW`
/// once per process.
#[test]
fn propose_settled_after_withdrawal_through_tools_call() {
    // The bench clock OnceLock and counter are read by every tools/call.
    if crate::reexec::run_in_child() {
        return;
    }
    std::env::set_var("MOOT_BENCH_EPOCH_NOW", PROPOSE_PINNED_ISO);

    let registry = conflicting_claims_registry();
    let (coordinator, handle) = (Arc::clone(&registry.default.coord), registry.default.handle.clone());
    let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None);
    let released = released_output_schema(&dispatcher, "moot_propose_contradictions");
    let hunt = hunt_through_tools_call(&dispatcher);
    let analysis_ref = analysis_ref_of(&hunt);
    let ids = hunt_candidate_ids(&hunt);
    let requested = vec![ids[1].clone(), ids[0].clone()];

    let filed = propose_through_tools_call(&dispatcher, &analysis_ref, &requested);
    let filed_data = &filed["result"]["structuredContent"]["data"];
    let filed_statuses = assert_propose_data(
        filed_data, &requested, &candidate_pairs(&hunt), &tunnel_endpoints(&coordinator, &handle), &analysis_ref, HUNT_EXPIRES_AT,
    );
    assert_eq!(filed_statuses, ["created", "created"], "the first proposal files both tunnels");
    let withdrawn_tunnel = filed_data["candidates"][0]["tunnel_id"].as_str().expect("created row carries its tunnel").to_owned();
    let kept_tunnel = filed_data["candidates"][1]["tunnel_id"].as_str().expect("created row carries its tunnel").to_owned();

    let reject_request = serving_lib::JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(serde_json::json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": { "name": "moot_review_tunnel", "arguments": { "tunnel_id": withdrawn_tunnel, "decision": "reject" },
            "first_party_provider": aria_mcp::first_party_provider::compatibility() }
    })).unwrap()).expect("test request must decode");
    let reject = serde_json::from_slice::<serde_json::Value>(&dispatcher.handle_authenticated(&reject_request,
        &aria_mcp::community_handler::AuthenticatedLane::manager_session(
            &aria_mcp::community_handler::ManagerLaneCapability::for_testing())).expect("answered").encoded())
        .expect("response must serialize");
    assert_eq!(reject["result"]["isError"], false, "{reject}");
    assert_eq!(reject["result"]["structuredContent"]["data"], serde_json::json!({}), "{reject}");

    let retried = propose_through_tools_call(&dispatcher, &analysis_ref, &requested);
    assert_conforms(&retried["result"]["structuredContent"], &released, "retried");
    let retried_statuses = assert_propose_data(
        &retried["result"]["structuredContent"]["data"], &requested, &candidate_pairs(&hunt), &tunnel_endpoints(&coordinator, &handle), &analysis_ref, HUNT_EXPIRES_AT,
    );
    assert_eq!(retried_statuses, ["settled", "existing"], "the withdrawn pair settles and the live pair answers existing");
    let retried_rows = retried["result"]["structuredContent"]["data"]["candidates"]
        .as_array()
        .expect("retried candidates is an array");
    assert_eq!(retried_rows[1]["tunnel_id"], kept_tunnel.as_str(), "the live pair keeps its tunnel_id");
}
