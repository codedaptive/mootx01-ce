// codechi:test rit
//! Propose through `tools/call`: the released envelope, the cached expiry and the
//! request order of its rows.

use std::sync::Arc;

use aria_mcp::dispatcher::Dispatcher;

use super::contradictions_support::{
    analysis_ref_of, candidate_pairs, conflicting_claims_registry, hunt_candidate_ids, hunt_through_tools_call,
    propose_through_tools_call, tunnel_endpoints, PROPOSE_PINNED_ISO,
};
use super::support::{assert_conforms, assert_propose_data, released_output_schema, HUNT_EXPIRES_AT};

/// Propose through `tools/call` returns the released envelope in full. The whole
/// `structuredContent` validates against the `outputSchema` that `tools/list`
/// advertises, and the data carries exactly the released keys with the contract
/// checks of `assert_propose_data`. Runs in a fresh process because the bench
/// clock reads `MOOT_BENCH_EPOCH_NOW` once per process.
#[test]
fn propose_success_envelope_matches_released_schema_through_tools_call() {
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

    let response = propose_through_tools_call(&dispatcher, &analysis_ref, &requested);
    let envelope = &response["result"]["structuredContent"];
    assert_conforms(envelope, &released, "propose");
    let statuses = assert_propose_data(
        &envelope["data"], &requested, &candidate_pairs(&hunt), &tunnel_endpoints(&coordinator, &handle), &analysis_ref, HUNT_EXPIRES_AT,
    );
    assert!(
        statuses.iter().all(|status| status.as_str() == "created"),
        "a first proposal files both candidates: {statuses:?}"
    );
}

/// The proposal's `expires_at` is the hunt's cached expiry, not a new one. The
/// hunt is stamped 22:13:20.999Z and the proposal 22:13:21.999Z, a later
/// fractional instant. A recomputed expiry (the proposal instant plus the TTL,
/// 22:23:21.999Z) and a rounded one (22:23:21Z) both read :21; the cached stamp
/// floored to whole seconds reads :20. The proposal names the hunt's first
/// candidate only. Runs in a fresh process, as above.
#[test]
fn propose_expiry_is_the_hunt_stamp_at_a_later_fractional_instant_through_tools_call() {
    // The bench clock OnceLock and counter are read by every tools/call.
    if crate::reexec::run_in_child() {
        return;
    }
    std::env::set_var("MOOT_BENCH_EPOCH_NOW", PROPOSE_PINNED_ISO);

    let registry = conflicting_claims_registry();
    let (coordinator, handle) = (Arc::clone(&registry.default.coord), registry.default.handle.clone());
    let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None);
    let hunt = hunt_through_tools_call(&dispatcher);
    assert_eq!(hunt["expires_at"], HUNT_EXPIRES_AT, "the hunt floors its cached expiry: {hunt}");
    let analysis_ref = analysis_ref_of(&hunt);
    let requested = vec![hunt_candidate_ids(&hunt)[0].clone()];

    let response = propose_through_tools_call(&dispatcher, &analysis_ref, &requested);
    let envelope = &response["result"]["structuredContent"];
    assert_propose_data(
        &envelope["data"], &requested, &candidate_pairs(&hunt), &tunnel_endpoints(&coordinator, &handle), &analysis_ref, HUNT_EXPIRES_AT,
    );
}

/// Proposal rows keep the request order and statuses without echoing candidate IDs. The
/// request names the hunt's second and first candidates, so it differs from the
/// hunt's order. The first proposal files both candidates as created; the repeat
/// of the same request reports both rows as existing, with the same tunnel ID and
/// lifecycle row for row. Runs in a fresh process, as above.
#[test]
fn propose_candidates_keep_request_order_ids_and_statuses_through_tools_call() {
    use std::collections::BTreeSet;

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

    let first = propose_through_tools_call(&dispatcher, &analysis_ref, &requested);
    assert_conforms(&first["result"]["structuredContent"], &released, "first");
    let first_statuses = assert_propose_data(
        &first["result"]["structuredContent"]["data"], &requested, &candidate_pairs(&hunt), &tunnel_endpoints(&coordinator, &handle), &analysis_ref, HUNT_EXPIRES_AT,
    );
    assert!(
        first_statuses.iter().all(|status| status.as_str() == "created"),
        "the first proposal files every candidate: {first_statuses:?}"
    );
    let first_rows = first["result"]["structuredContent"]["data"]["candidates"]
        .as_array()
        .expect("first candidates is an array");
    let filed_tunnels: BTreeSet<&str> = first_rows
        .iter()
        .map(|row| row["tunnel_id"].as_str().expect("created row carries its tunnel"))
        .collect();
    assert_eq!(filed_tunnels.len(), requested.len(), "each candidate files its own tunnel");

    let repeat = propose_through_tools_call(&dispatcher, &analysis_ref, &requested);
    assert_conforms(&repeat["result"]["structuredContent"], &released, "repeat");
    let repeat_statuses = assert_propose_data(
        &repeat["result"]["structuredContent"]["data"], &requested, &candidate_pairs(&hunt), &tunnel_endpoints(&coordinator, &handle), &analysis_ref, HUNT_EXPIRES_AT,
    );
    assert!(
        repeat_statuses.iter().all(|status| status.as_str() == "existing"),
        "a repeat finds every candidate's tunnel: {repeat_statuses:?}"
    );
    let repeat_rows = repeat["result"]["structuredContent"]["data"]["candidates"]
        .as_array()
        .expect("repeat candidates is an array");
    for (created, existing) in first_rows.iter().zip(repeat_rows) {
        assert_eq!(created["tunnel_id"], existing["tunnel_id"], "a repeat returns the same tunnel");
        assert_eq!(created["lifecycle"], existing["lifecycle"], "a repeat keeps the tunnel's lifecycle");
    }
}
