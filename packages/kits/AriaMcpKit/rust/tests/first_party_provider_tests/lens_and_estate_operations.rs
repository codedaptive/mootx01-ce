// codechi:test rit
//! Lens and estate-inspection operations through the provider.

use aria_mcp::community_handler::{AuthenticatedLane, ManagerLaneCapability};
use aria_mcp::{dispatcher::Dispatcher, estate_registry::EstateRegistry};
use serde_json::json;

use super::support::*;

#[test]
fn operation_list_lenses_contains_only_provider_names_and_provider_identity() {
    let result = manager_result(&dispatcher(), &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing()), "moot_list_lenses", vector_arguments("moot_list_lenses"));
    assert_eq!(result["isError"], false, "{result}");
    let structured = &result["structuredContent"];
    assert_eq!(structured["meta"]["build_id"], "1.3.0");
    assert_eq!(structured["meta"]["capability_digest"], DIGEST);
    let tools = structured["data"]["tools"].as_array().unwrap();
    assert!(!tools.is_empty());
    let vector = vectors();
    let operations = vector["operations"].as_array().unwrap();
    for tool in tools {
        assert_ne!(tool["name"], "moot_lens_bias");
        assert!(operations.iter().any(|operation| operation["name"] == tool["name"]), "{tool}");
    }
}

#[test]
fn operation_lens_keystones_returns_empty_graph() {
    let data = success(&dispatcher(), &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing()), "moot_lens_keystones", vector_arguments("moot_lens_keystones"));
    assert_eq!(data["keystones"], json!([]));
}

#[test]
fn operation_lens_theme_weather_returns_weather_array() {
    let data = success(&dispatcher(), &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing()), "moot_lens_theme_weather", vector_arguments("moot_lens_theme_weather"));
    assert!(data["weather"].is_array(), "{data}");
}

#[test]
fn operation_lens_cohesion_returns_considered_count() {
    let data = success(&dispatcher(), &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing()), "moot_lens_cohesion", vector_arguments("moot_lens_cohesion"));
    assert!(data["considered"].is_number(), "{data}");
}

#[test]
fn operation_lens_contradiction_returns_empty_tunnels() {
    let data = success(&dispatcher(), &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing()), "moot_lens_contradiction", vector_arguments("moot_lens_contradiction"));
    assert_eq!(data["contradictsTunnels"], json!([]));
}

#[test]
fn operation_lens_drift_returns_split_counts() {
    let data = success(&dispatcher(), &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing()), "moot_lens_drift", vector_arguments("moot_lens_drift"));
    assert!(data["beforeCount"].is_number(), "{data}");
    assert!(data["afterCount"].is_number(), "{data}");
}

#[test]
fn operation_estate_status_returns_the_selected_estate() {
    let registry = EstateRegistry::new_inmemory();
    let estate_id = uuid::Uuid::from_bytes(registry.default.handle.estate_uuid).hyphenated().to_string();
    let dispatcher = Dispatcher::new(registry, "test", "1", "test", None);
    let data = success(&dispatcher, &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing()), "moot_estate_status", vector_arguments("moot_estate_status"));
    assert_eq!(data["estate_id"], estate_id);
}

#[test]
fn operation_drain_status_lists_registered_drains() {
    let data = success(&dispatcher(), &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing()), "moot_drain_status", vector_arguments("moot_drain_status"));
    assert!(data["drains"].as_array().unwrap().iter().any(|drain| drain["name"] == "fact_extraction"), "{data}");
}

#[test]
fn operation_rebuild_status_starts_idle() {
    let data = success(&dispatcher(), &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing()), "moot_rebuild_status", vector_arguments("moot_rebuild_status"));
    assert_eq!(data["state"], "idle");
}

#[test]
fn operation_timing_report_has_epoch_start() {
    let data = success(&dispatcher(), &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing()), "moot_timing_report", vector_arguments("moot_timing_report"));
    assert_eq!(data["since_ms"], 0);
}
