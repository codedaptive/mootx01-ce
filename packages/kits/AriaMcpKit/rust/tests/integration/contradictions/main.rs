//! Contradiction proposal batches through the tools surface and a real GLK estate,
//! and the operation failure reported for a poisoned coordinator lock.
//! Filing uses estate storage; the lock test poisons the lock from a spawned thread.

extern crate sqlcipher;

#[path = "../../reexec.rs"]
mod reexec;
#[path = "../../contradictions_support.rs"]
mod contradictions_support;

use aria_mcp::dispatcher::Dispatcher;
use aria_mcp::v2::contradictions::{execute_coordinator_proposal, V2ContradictionAnalysisCache, V2ContradictionProposalRequest};
use contradictions_support::*;
use locus_kit::{frames::MutationKind, tunnel_operational::TunnelKind};
use std::{collections::BTreeSet, sync::{Arc, Mutex}};

/// The endpoint edit's instant, in epoch milliseconds: after the hunt's pinned
/// instant (`PROPOSE_PINNED_ISO`, 1_700_000_000_999) and before the proposal
/// one bench step later, so the edit lands between the two.
const ENDPOINT_EDIT_AT_MS: i64 = 1_700_000_001_000;

#[test]
fn propose_poisoned_coordinator_lock_is_operation_failed() {
    let coordinator = Arc::new(Mutex::new(genius_locus_kit::coordinator::EstateCoordinator::new()));
    let poisoned = Arc::clone(&coordinator);
    assert!(std::thread::spawn(move || {
        let _guard = poisoned.lock().unwrap();
        panic!("poison coordinator lock");
    }).join().is_err());
    let handle = genius_locus_kit::handle::EstateHandle::new([1; 16], 0, 0).unwrap();
    let mut cache = V2ContradictionAnalysisCache::new();
    cache.store_hunt("analysis".into(), vec!["candidate".into()], binding(), vec![finding()], 100).unwrap();
    let request = V2ContradictionProposalRequest {
        analysis_ref: "analysis".into(), candidate_ids: vec!["candidate".into()], estate_id: None,
    };
    let refusal = execute_coordinator_proposal(&coordinator, &handle, &mut cache, &request, &binding(), 101).unwrap_err();
    assert_eq!(refusal.code, "operation_failed");
    assert!(!refusal.retryable);
    assert!(!refusal.message.is_empty());
    assert_ne!(refusal.message, "the contradiction analysis is stale; run the hunt again");
}

fn pair(candidate: &serde_json::Value) -> BTreeSet<String> {
    ["source", "target"].into_iter().map(|endpoint| {
        candidate[endpoint]["memory_id"].as_str().expect("endpoint memory id").to_owned()
    }).collect()
}

#[test]
fn propose_stale_after_good_candidate_files_nothing() {
    if crate::reexec::run_in_child() { return; }
    std::env::set_var("MOOT_BENCH_EPOCH_NOW", PROPOSE_PINNED_ISO);

    let registry = conflicting_claims_registry();
    let coordinator = Arc::clone(&registry.default.coord);
    let handle = registry.default.handle;
    let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None);
    let hunt = hunt_through_tools_call(&dispatcher);
    let ids = hunt_candidate_ids(&hunt);
    let candidates = hunt["candidates"].as_array().expect("hunt candidates");
    let first = pair(&candidates[0]);
    let second = pair(&candidates[1]);
    let edited = second.difference(&first).next().expect("second pair has a distinct endpoint");
    coordinator.lock().expect("coordinator lock").mutate_at(
        &handle, edited, MutationKind::SetSubject("Changed after the hunt".into()), None, ENDPOINT_EDIT_AT_MS,
    ).expect("edit second candidate endpoint");

    let response = call(&dispatcher, "moot_propose_contradictions", serde_json::json!({
        "analysis_ref": analysis_ref_of(&hunt), "candidate_ids": [&ids[0], &ids[1]],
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
    assert!(!filed.contains(&first), "first candidate was filed: {filed:?}");
    assert!(!filed.contains(&second), "stale candidate was filed: {filed:?}");
}

#[test]
fn propose_all_fresh_files_every_candidate() {
    if crate::reexec::run_in_child() { return; }
    std::env::set_var("MOOT_BENCH_EPOCH_NOW", PROPOSE_PINNED_ISO);

    let registry = conflicting_claims_registry();
    let coordinator = Arc::clone(&registry.default.coord);
    let handle = registry.default.handle;
    let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None);
    let hunt = hunt_through_tools_call(&dispatcher);
    let ids = hunt_candidate_ids(&hunt);
    let candidates = hunt["candidates"].as_array().expect("hunt candidates");
    let first = pair(&candidates[0]);
    let second = pair(&candidates[1]);
    let response = propose_through_tools_call(&dispatcher, &analysis_ref_of(&hunt), &ids[..2]);
    let rows = response["result"]["structuredContent"]["data"]["candidates"].as_array().expect("proposal rows");
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().all(|row| row.get("candidate_id").is_none()), "rows join by position, not by an echoed id (R-370)");
    assert_eq!(rows[0]["status"], "created");
    assert_eq!(rows[1]["status"], "created");
    // Rows are in request order: row i's tunnel joins the pair of ids[i].
    let pairs = candidate_pairs(&hunt);
    let tunnels = tunnel_endpoints(&coordinator, &handle);
    for (row, id) in rows.iter().zip(&ids[..2]) {
        let tunnel_id = row["tunnel_id"].as_str().expect("created row carries its tunnel");
        assert_eq!(tunnels.get(tunnel_id), Some(&pairs[id]), "row for {id} names the tunnel filed for its pair: {tunnels:?}");
    }
    let lowered = |pair: BTreeSet<String>| pair.into_iter().map(|id| id.to_lowercase()).collect::<BTreeSet<_>>();
    assert_eq!(pairs[&ids[0]], lowered(first));
    assert_eq!(pairs[&ids[1]], lowered(second));
}
