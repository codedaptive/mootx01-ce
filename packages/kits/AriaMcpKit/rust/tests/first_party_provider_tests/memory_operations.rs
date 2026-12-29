// codechi:test rit
//! Memory operations through the provider, and memory_list cursors across
//! manager sessions.

use aria_mcp::community_handler::{AuthenticatedLane, ManagerLaneCapability};
use serde_json::json;

use super::support::*;

#[test]
fn operation_memory_get_returns_seeded_memory() {
    let dispatcher = dispatcher();
    let id = seed_memory(&dispatcher, "Lake path", "main");
    let mut arguments = vector_arguments("moot_memory_get");
    arguments["memory_id"] = json!(id);
    let data = success(&dispatcher, &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing()), "moot_memory_get", arguments);
    assert_eq!(data["memories"][0]["memory_id"], id);
}

#[test]
fn operation_memory_list_finds_seeded_memory() {
    let dispatcher = dispatcher();
    let id = seed_memory(&dispatcher, "Lake path", "main");
    let data = success(&dispatcher, &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing()), "moot_memory_list", vector_arguments("moot_memory_list"));
    assert!(data["memories"].as_array().unwrap().iter().any(|row| row["memory_id"] == id), "{data}");
}

#[test]
fn operation_memory_search_finds_exportable_seed() {
    let dispatcher = dispatcher();
    let id = seed_memory(&dispatcher, "Lake path", "main");
    let private = open_call(&dispatcher, "moot_file_memory", json!({"content":"Lake path private lake path", "subject":"Private lake path", "location":"field notes", "wing":"main", "exportability":"private", "impatient":true}))["memory_id"].as_str().unwrap().to_owned();
    let data = success(&dispatcher, &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing()), "moot_memory_search", vector_arguments("moot_memory_search"));
    let rows = data["results"].as_array().unwrap();
    assert!(rows.iter().any(|row| row["memory_id"] == id), "{data}");
    assert!(!rows.iter().any(|row| row["memory_id"] == private), "{data}");
}

#[test]
fn operation_update_memory_normalizes_id() {
    let dispatcher = dispatcher();
    let id = seed_memory(&dispatcher, "Lake path", "main");
    let mut arguments = vector_arguments("moot_update_memory");
    arguments["id"] = json!(id);
    let lane = AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing());
    let data = success(&dispatcher, &lane, "moot_update_memory", arguments);
    assert_eq!(data, json!({}));
    let read = success(&dispatcher, &lane, "moot_memory_get", json!({"memory_id":id}));
    assert_eq!(read["memories"][0]["confirmation"], "userConfirmed");
}

#[test]
fn operation_withdraw_memory_normalizes_id() {
    let dispatcher = dispatcher();
    let id = seed_memory(&dispatcher, "Lake path", "main");
    let mut arguments = vector_arguments("moot_withdraw_memory");
    arguments["id"] = json!(id);
    let data = success(&dispatcher, &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing()), "moot_withdraw_memory", arguments);
    assert_eq!(data, json!({}));
    let read = manager_result(&dispatcher, &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing()), "moot_memory_get", json!({"memory_id":id}));
    assert_eq!(read["isError"], true);
    assert_eq!(read["structuredContent"]["error"]["code"], "memory_not_found");
}

#[test]
fn operation_erase_memory_normalizes_id_and_confirmed() {
    let dispatcher = dispatcher();
    let id = seed_memory(&dispatcher, "Lake path", "main");
    let mut arguments = vector_arguments("moot_erase_memory");
    arguments["id"] = json!(id);
    let data = success(&dispatcher, &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing()), "moot_erase_memory", arguments);
    assert_eq!(data["outcome"], "tombstoned");
    assert!(data.get("memory_id").is_none());
    let read = manager_result(&dispatcher, &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing()), "moot_memory_get", json!({"memory_id":id}));
    assert_eq!(read["isError"], true);
    assert_eq!(read["structuredContent"]["error"]["code"], "memory_not_found");
}

#[test]
fn operation_confirm_memory_normalizes_id() {
    let dispatcher = dispatcher();
    let id = seed_memory(&dispatcher, "Lake path", "main");
    let mut arguments = vector_arguments("moot_confirm_memory");
    arguments["id"] = json!(id);
    let lane = AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing());
    let data = success(&dispatcher, &lane, "moot_confirm_memory", arguments);
    assert_eq!(data, json!({}));
    let read = success(&dispatcher, &lane, "moot_memory_get", json!({"memory_id":id}));
    assert_eq!(read["memories"][0]["confirmation"], "userConfirmed");
}

#[test]
fn operation_move_memory_without_wing_keeps_stored_wing() {
    let dispatcher = dispatcher();
    let lane = AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing());
    let id = seed_memory(&dispatcher, "Lake path", "Retained Native Wing");
    let mut arguments = vector_arguments("moot_move_memory");
    arguments["id"] = json!(id);
    arguments["location"] = json!("new room");
    let data = success(&dispatcher, &lane, "moot_move_memory", arguments);
    assert_eq!(data, json!({}));
    let read = success(&dispatcher, &lane, "moot_memory_get", json!({"memory_id":id}));
    assert_eq!(read["memories"][0]["placement"]["wing"], "Retained Native Wing");
    assert_eq!(read["memories"][0]["placement"]["room"], "new room");
}

#[test]
fn operation_link_memories_connects_seeded_rows() {
    let dispatcher = dispatcher();
    let first = seed_memory(&dispatcher, "First lake path", "main");
    let second = seed_memory(&dispatcher, "Second lake path", "main");
    let mut arguments = vector_arguments("moot_link_memories");
    arguments["from_id"] = json!(first);
    arguments["to_id"] = json!(second);
    let data = success(&dispatcher, &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing()), "moot_link_memories", arguments);
    assert!(data["tunnel_id"].is_string());
    assert!(data.get("from_id").is_none());
    assert!(data.get("to_id").is_none());
    assert!(data.get("kind").is_none());
}

#[test]
fn memory_list_cursor_is_not_usable_in_another_manager_session() {
    let dispatcher = dispatcher();
    seed_memory(&dispatcher, "page one", "cursor wing");
    seed_memory(&dispatcher, "page two", "cursor wing");
    let capability = ManagerLaneCapability::for_testing();
    let first_lane = AuthenticatedLane::manager_session(&capability);
    let second_lane = AuthenticatedLane::manager_session(&capability);
    let first = success(&dispatcher, &first_lane, "moot_memory_list", json!({"wing":"cursor wing","limit":1}));
    assert_eq!(first["has_more"], true);
    let cursor = first["next_cursor"].as_str().unwrap();
    let result = manager_result(&dispatcher, &second_lane, "moot_memory_list", json!({"wing":"cursor wing","limit":1,"cursor":cursor}));
    assert_eq!(result["isError"], true);
    assert_eq!(result["structuredContent"]["error"]["code"], "cursor_expired");
}

#[test]
fn memory_list_cursor_follows_within_one_manager_session() {
    let dispatcher = dispatcher();
    let first_id = seed_memory(&dispatcher, "page one", "cursor wing");
    let second_id = seed_memory(&dispatcher, "page two", "cursor wing");
    // Each manager_session call is a distinct session; reuse the same lane for the cursor.
    let lane = AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing());
    let first = success(&dispatcher, &lane, "moot_memory_list", json!({"wing":"cursor wing","limit":1}));
    assert_eq!(first["has_more"], true, "{first}");
    let cursor = first["next_cursor"].as_str().unwrap();
    let second = success(&dispatcher, &lane, "moot_memory_list", json!({"wing":"cursor wing","limit":1,"cursor":cursor}));
    assert_eq!(second["has_more"], false, "{second}");
    assert_eq!(first["revision"], second["revision"]);
    let mut returned = vec![first["memories"][0]["memory_id"].as_str().unwrap(), second["memories"][0]["memory_id"].as_str().unwrap()];
    returned.sort();
    let mut expected = vec![first_id.as_str(), second_id.as_str()];
    expected.sort();
    assert_eq!(returned, expected);
}
