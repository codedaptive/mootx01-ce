// codechi:test rit
//! Connection, fact, journal and precise-recall operations through the
//! provider.

use aria_mcp::community_handler::{AuthenticatedLane, ManagerLaneCapability};
use serde_json::json;

use super::support::*;

#[test]
fn operation_review_tunnel_normalizes_verdict_and_refuses_missing_tunnel() {
    let dispatcher = dispatcher();
    let result = manager_result(&dispatcher, &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing()), "moot_review_tunnel", vector_arguments("moot_review_tunnel"));
    assert_eq!(result["isError"], true);
    assert_eq!(result["structuredContent"]["error"]["code"], "mutation_unavailable");
    assert_eq!(result["structuredContent"]["error"]["retryable"], false);
    assert_eq!(result["structuredContent"]["error"]["message"], "The requested mutation is unavailable in the selected estate.");
}

#[test]
fn review_tunnel_verdict_rejects_a_seeded_proposal() {
    let dispatcher = dispatcher();
    let first = seed_memory(&dispatcher, "proposal source", "main");
    let second = seed_memory(&dispatcher, "proposal target", "main");
    let proposal = open_call(&dispatcher, "moot_link_memories", json!({"from_id":first,"to_id":second,"relationship":"supports","proposed":true}));
    assert!(proposal.get("lifecycle").is_none());
    let tunnel_id = proposal["tunnel_id"].as_str().unwrap();
    let data = success(&dispatcher, &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing()), "moot_review_tunnel", json!({"tunnel_id":tunnel_id,"verdict":"reject"}));
    assert_eq!(data, json!({}));
}

#[test]
fn operation_connection_proposals_returns_empty_inventory() {
    let data = success(&dispatcher(), &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing()), "moot_connection_proposals", vector_arguments("moot_connection_proposals"));
    assert_eq!(data["edges"], json!([]));
}

#[test]
fn operation_file_fact_returns_filed_values() {
    let data = success(&dispatcher(), &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing()), "moot_file_fact", vector_arguments("moot_file_fact"));
    assert!(data["fact_id"].is_string());
    assert!(data.get("subject").is_none());
    assert!(data.get("predicate").is_none());
    assert!(data.get("object").is_none());
}

#[test]
fn operation_fact_search_honors_exact_subject_and_sourceless_selector() {
    let dispatcher = dispatcher();
    let exact = seed_fact(&dispatcher, "lake path");
    let other = seed_fact(&dispatcher, "Lake path");
    let data = success(&dispatcher, &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing()), "moot_fact_search", vector_arguments("moot_fact_search"));
    let rows = data["facts"].as_array().unwrap();
    assert!(rows.iter().any(|row| row["fact_id"] == exact), "{data}");
    assert!(!rows.iter().any(|row| row["fact_id"] == other), "{data}");
}

#[test]
fn operation_retire_fact_normalizes_id() {
    let dispatcher = dispatcher();
    let id = seed_fact(&dispatcher, "Lake path");
    let mut arguments = vector_arguments("moot_retire_fact");
    arguments["id"] = json!(id);
    let lane = AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing());
    let data = success(&dispatcher, &lane, "moot_retire_fact", arguments);
    assert_eq!(data, json!({}));
    let after = success(&dispatcher, &lane, "moot_fact_search", json!({"subject_exact":"Lake path"}));
    assert!(!after["facts"].as_array().unwrap().iter().any(|fact| fact["fact_id"] == id));
}

#[test]
fn operation_review_fact_refuses_unknown_fact() {
    let result = manager_result(&dispatcher(), &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing()), "moot_review_fact", vector_arguments("moot_review_fact"));
    assert_eq!(result["isError"], true);
    assert_eq!(result["structuredContent"]["error"]["code"], "operation_failed");
    assert_eq!(result["structuredContent"]["error"]["message"], "The target fact is not available to this caller.");
}

#[test]
fn operation_read_journal_returns_empty_new_estate_journal() {
    let data = success(&dispatcher(), &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing()), "moot_read_journal", vector_arguments("moot_read_journal"));
    assert_eq!(data["entries"], json!([]));
}

#[test]
fn operation_recall_precise_returns_exportable_seed() {
    let dispatcher = dispatcher();
    let id = seed_memory(&dispatcher, "Lake path", "main");
    let private = open_call(&dispatcher, "moot_file_memory", json!({"content":"Lake path private lake path", "subject":"Private lake path", "location":"field notes", "wing":"main", "exportability":"private", "impatient":true}))["memory_id"].as_str().unwrap().to_owned();
    let data = success(&dispatcher, &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing()), "moot_recall_precise", vector_arguments("moot_recall_precise"));
    let rows = data["results"].as_array().unwrap();
    assert!(rows.iter().any(|row| row["id"] == id), "{data}");
    assert!(!rows.iter().any(|row| row["id"] == private), "{data}");
}
