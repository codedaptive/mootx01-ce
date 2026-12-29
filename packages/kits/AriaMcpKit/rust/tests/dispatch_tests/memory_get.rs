// codechi:test rit
//! moot_memory_get by id, and estate-id routing for memory_get and file_memory.

use std::collections::BTreeMap;

use crate::test_support::SelectedV2Session;
use crate::dispatch_support::{args, is_success, selected_data};
use super::support::{is_tool_error, file_one_memory, file_one_memory_v2};

use aria_mcp::{
    estate_registry::EstateRegistry,
};
use serving_lib::JsonValue;

// ---------------------------------------------------------------------------
// 4b. Tier 1 — moot_memory_get (fetch-drawer-by-ID)
//
// Covers: found (verbatim content, metadata, linked-tunnel summary); not-found
// (fake id and gate-failed ids alike); and estateID routing (the direct-routing
// restriction).
// ---------------------------------------------------------------------------

#[test]
fn memory_get_found_returns_full_content_verbatim() {
    let registry = EstateRegistry::new_inmemory_bare();
    let id = file_one_memory(&registry, "verbatim content for memory-get test", "lab/notes");
    let session = SelectedV2Session::new(registry);

    let result = session.call(
        "moot_memory_get",
        &args!["memory_id" => id.as_str()],
    )
    .expect("memory_get must not throw");
    assert!(is_success(&result), "memory_get must succeed; got: {result:?}");
    assert!(
        selected_data(&result)["memories"][0]["memory_id"] == serde_json::json!(id),
        "response must echo the memory id; got: {result:?}"
    );
    assert!(
        selected_data(&result)["memories"][0]["content"] == serde_json::json!("verbatim content for memory-get test"),
        "response must include exact verbatim content; got: {result:?}"
    );
}

#[test]
fn memory_get_includes_metadata_and_linked_tunnel_summary() {
    let registry = EstateRegistry::new_inmemory_bare();
    let from_id = file_one_memory(&registry, "memory-get link source", "alpha/hub");
    let to_id = file_one_memory(&registry, "memory-get link target", "beta/spoke");
    let session = SelectedV2Session::new(registry);
    let link = session.call(
        "moot_link_memories",
        &args!["from_id" => from_id.as_str(), "to_id" => to_id.as_str(), "relationship" => "elaborates"],
    )
    .expect("link_memories must not throw");
    assert!(is_success(&link), "link_memories must succeed; got: {link:?}");

    let result = session.call(
        "moot_memory_get",
        &args!["memory_id" => from_id.as_str()],
    )
    .expect("memory_get must not throw");
    assert!(is_success(&result), "memory_get must succeed; got: {result:?}");
    assert!(
        selected_data(&result)["memories"][0]["tunnels"].as_array().is_some_and(|rows| rows.len() == 1)
            && selected_data(&result)["memories"][0]["tunnels"][0]["kind"] == serde_json::json!("elaborates"),
        "response must summarize the one linked tunnel; got: {result:?}"
    );
}

#[test]
fn memory_get_not_found_returns_standard_structured_error() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let fake_id = "ffffffff-ffff-ffff-ffff-ffffffffffff";

    let result = session.call(
        "moot_memory_get",
        &args!["memory_id" => fake_id],
    ).expect("selected v2 get returns a tool result");
    assert!(
        is_tool_error(&result) && result["structuredContent"]["error"]["code"] == serde_json::json!("memory_not_found"),
        "error must be the standard not-found shape; got: {result:?}"
    );
}

#[test]
fn memory_get_withdrawn_drawer_is_reported_not_found() {
    // Containment-gate parity with moot_memory_search: a drawer that fails the
    // default state gate (withdrawn is outside the currentlyBelieve cluster)
    // must report the SAME "Memory not found" shape as a genuinely absent id —
    // the by-id door must not become a gate bypass.
    let registry = EstateRegistry::new_inmemory_bare();
    let id = file_one_memory(&registry, "withdraw-then-get target", "lab");
    let session = SelectedV2Session::new(registry);
    let withdraw = session.call(
        "moot_withdraw_memory",
        &args!["memory_id" => id.as_str(), "reason" => "obsolete"],
    )
    .expect("withdraw_memory must not throw");
    assert!(is_success(&withdraw), "withdraw must succeed; got: {withdraw:?}");

    let result = session.call(
        "moot_memory_get",
        &args!["memory_id" => id.as_str()],
    ).expect("selected v2 get returns a tool result");
    assert!(
        is_tool_error(&result) && result["structuredContent"]["error"]["code"] == serde_json::json!("memory_not_found"),
        "withdrawn drawer must produce the standard not-found shape; got: {result:?}"
    );
}


// ── estate_id routing: only the default estate is addressable ──

#[test]
fn memory_get_omitted_estate_id_hits_default_estate() {
    let registry = EstateRegistry::new_inmemory_bare();
    let session = SelectedV2Session::new(registry);
    let id = file_one_memory_v2(&session, "default-estate memory-get content", "lab");

    let result = session.call(
        "moot_memory_get",
        &args!["memory_id" => id.as_str()],
    )
    .expect("memory_get must not throw");
    assert!(is_success(&result), "omitted estateID must resolve to the default estate; got: {result:?}");
}

#[test]
fn memory_get_explicit_default_estate_id_is_accepted() {
    let registry = EstateRegistry::new_inmemory_bare();
    let session = SelectedV2Session::new(registry);
    let id = file_one_memory_v2(&session, "explicit-default-estate memory-get content", "lab");
    let default_id = session.default.estate_id.to_string();

    let result = session.call(
        "moot_memory_get",
        &args!["memory_id" => id.as_str(), "estate_id" => default_id.as_str()],
    )
    .expect("memory_get must not throw");
    assert!(is_success(&result), "explicit default estateID must be accepted; got: {result:?}");
}

#[test]
fn memory_get_non_default_estate_id_is_refused() {
    // Direct tool calls may only target the default estate.
    let mut registry = EstateRegistry::new_inmemory_bare();
    let other_id = registry.register_inmemory("owner-two");
    let session = SelectedV2Session::new(registry);
    let id = file_one_memory_v2(&session, "non-default-estate memory-get content", "lab");

    let result = session.call(
        "moot_memory_get",
        &args!["memory_id" => id.as_str(), "estate_id" => other_id.to_string().as_str()],
    )
    .expect("a registered non-default estate is a public refusal result");
    assert_eq!(result["isError"], true);
    let error = &result["structuredContent"]["error"];
    assert_eq!(error["code"], "invalid_argument");
    assert_eq!(error["message"], "The requested estate is not available to this caller.");
    assert_eq!(error["retryable"], false);
    assert_eq!(result["content"][0]["text"], "The requested estate is not available to this caller.");
    let search = session.call(
        "moot_memory_search",
        &args!["query" => "foreign estate", "estate_id" => other_id.to_string()],
    ).expect("foreign-estate search must return a refusal");
    assert_eq!(search["isError"], true);
    assert_eq!(search["structuredContent"]["error"], *error);
    assert_eq!(search["content"][0], result["content"][0]);
}

#[test]
fn file_memory_non_default_estate_id_is_refused() {
    let mut registry = EstateRegistry::new_inmemory_bare();
    let other_id = registry.register_inmemory("owner-two");
    let session = SelectedV2Session::new(registry);
    let arguments = args![
        "content" => "foreign estate filing", "subject" => "foreign estate filing",
        "location" => "lab", "estate_id" => other_id.to_string(),
    ];
    let result = session.call("moot_file_memory", &arguments)
        .expect("foreign-estate file must return a refusal");
    assert_eq!(result["isError"], true);
    let error = &result["structuredContent"]["error"];
    assert_eq!(error["code"], "invalid_argument");
    assert_eq!(error["message"], "The requested estate is not available to this caller.");
    assert_eq!(error["retryable"], false);
    assert_eq!(result["content"][0]["text"], "The requested estate is not available to this caller.");
    let search = session.call(
        "moot_memory_search",
        &args!["query" => "foreign estate", "estate_id" => other_id.to_string()],
    ).expect("foreign-estate search must return a refusal");
    assert_eq!(search["isError"], true);
    assert_eq!(search["structuredContent"]["error"], *error);
    assert_eq!(search["content"][0], result["content"][0]);
}
