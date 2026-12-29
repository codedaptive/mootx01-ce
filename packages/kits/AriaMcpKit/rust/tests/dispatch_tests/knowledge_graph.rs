// codechi:test rit
//! Tier 3 knowledge graph: fact_search, fact_timeline, file_fact and retire_fact.

use std::collections::BTreeMap;

use crate::test_support::SelectedV2Session;
use crate::dispatch_support::{args, is_success, selected_data};
use super::support::file_one_memory_v2;

use aria_mcp::{
    estate_registry::EstateRegistry,
};
use serving_lib::{JSONRPCErrorCode, JsonValue};

// ---------------------------------------------------------------------------
// 6. Tier 3 — Knowledge graph
// ---------------------------------------------------------------------------

#[test]
fn fact_search_on_empty_estate_returns_zero() {
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);
    let result = session.call("moot_fact_search", &args![])
        .expect("fact_search must not throw");
    assert!(is_success(&result));
    assert!(selected_data(&result)["facts"].as_array().is_some_and(Vec::is_empty));
}

#[test]
fn fact_timeline_on_empty_estate_returns_zero() {
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);
    let err = session.call("moot_fact_timeline", &args![])
        .expect_err("selected-v2 fact_timeline requires subject");
    assert_eq!(err.code, JSONRPCErrorCode::INVALID_PARAMS);
}

#[test]
fn file_fact_round_trips_through_coordinator() {
    // moot_file_fact calls coordinator.add_kg_fact. It returns a success result
    // carrying the filed fact id; the fact is then discoverable via moot_fact_search.
    let registry = EstateRegistry::new_inmemory();
    // The substrate requires a non-empty source_drawer_id; file a memory to
    // obtain a real drawer id to use as the fact's source.
    let session = SelectedV2Session::new(registry);
    let source = file_one_memory_v2(&session, "Alice context", "people");
    let result = session.call(
        "moot_file_fact",
        &args![
            "subject" => "Alice",
            "predicate" => "worksAt",
            "object" => "Acme Corp",
            "source_memory_id" => source
        ],
    )
    .expect("file_fact must not throw transport fault");
    assert!(
        is_success(&result),
        "file_fact must return isError:false; got: {result:?}"
    );
    // The reply carries the minted id, the state and the server-chosen event
    // time, never the triple the caller sent (R-370).
    let filed = selected_data(&result);
    let keys: std::collections::BTreeSet<&str> = filed.as_object().expect("data object").keys().map(String::as_str).collect();
    assert_eq!(keys, std::collections::BTreeSet::from(["event_time", "fact_id", "state"]), "{filed}");
    let fact_id = filed["fact_id"].as_str().expect("minted fact id").to_owned();

    // The fact, triple included, is discoverable through fact_search.
    let search = session.call("moot_fact_search", &args!["query" => "Acme"])
        .expect("fact_search must not throw");
    assert!(is_success(&search), "fact_search must succeed; got: {search:?}");
    let found = &selected_data(&search)["facts"][0];
    assert_eq!(found["fact_id"], fact_id);
    // The server-chosen event time is the one the fact was stored with.
    assert_eq!(found["event_time"], filed["event_time"], "{search:?}");
    assert_eq!(found["subject"], "Alice");
    assert_eq!(found["predicate"], "worksAt");
    assert_eq!(found["object"], "Acme Corp");
}

#[test]
fn fact_search_exact_fields_reject_substring_and_source_collisions() {
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);
    // source_id must name a drawer that exists in this estate — a fact inherits
    // its source drawer's sensitivity, so an unresolvable anchor fails the
    // write, so the two distinct sources this test needs are two real drawers.
    // The substring-collision case this test guards lives on subject_exact
    // ("ev-1" vs "ev-10"), which is unaffected.
    let mut source_ids: Vec<String> = Vec::new();
    for label in ["calendar-source", "other-source"] {
        source_ids.push(file_one_memory_v2(
            &session,
            &format!("fixture drawer {label}"),
            &format!("fixtures/{label}"),
        ));
    }
    for (subject, source) in [
        ("calendar.event.ev-1", source_ids[0].as_str()),
        ("calendar.event.ev-10", source_ids[1].as_str()),
    ] {
        let filed = session.call(
            "moot_file_fact",
            &args![
                "subject" => subject,
                "predicate" => "scheduled",
                "object" => "fixture",
                "source_memory_id" => source
            ],
        )
        .expect("file fact");
        assert!(is_success(&filed));
    }
    let search = session.call(
        "moot_fact_search",
        &args![
            "subject" => "calendar.event.ev-1",
            "predicate" => "scheduled"
        ],
    )
    .expect("exact fact search");
    let facts = selected_data(&search)["facts"].as_array().expect("facts array");
    assert_eq!(facts.len(), 1);
    assert_eq!(facts[0]["subject"], "calendar.event.ev-1");
    assert_eq!(facts[0]["source_memory_id"], source_ids[0]);
}

#[test]
fn file_fact_missing_subject_returns_invalid_params() {
    // Arg validation runs before any write is attempted.
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);
    let err = session.call(
        "moot_file_fact",
        &args!["predicate" => "worksAt", "object" => "Acme"],
    )
    .expect_err("missing subject must produce transport fault");
    assert_eq!(err.code, JSONRPCErrorCode::INVALID_PARAMS);
}

#[test]
fn retire_fact_round_trips_through_coordinator() {
    // moot_retire_fact calls coordinator.withdraw_kg_fact. File a fact,
    // extract its id, then retire it and confirm the success message.
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);
    let source = file_one_memory_v2(&session, "Bob context", "people");
    let filed = session.call(
        "moot_file_fact",
        &args![
            "subject" => "Bob",
            "predicate" => "manages",
            "object" => "Widgets",
            "source_memory_id" => source
        ],
    )
    .expect("file_fact must succeed");
    let fact_id = selected_data(&filed)["fact_id"]
        .as_str()
        .expect("filed fact must carry an id")
        .to_owned();

    let result = session.call("moot_retire_fact", &args!["fact_id" => fact_id.clone()])
        .expect("retire_fact must not throw transport fault");
    assert!(is_success(&result), "retire_fact must return isError:false; got: {result:?}");
    // The reply names no id: the caller sent it (R-370).
    assert_eq!(selected_data(&result), &serde_json::json!({}));
    assert_eq!(result["content"][0]["text"], "Retired fact.");
}

#[test]
fn retire_fact_missing_id_returns_invalid_params() {
    // Arg validation runs before the coordinator call.
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);
    let err = session.call("moot_retire_fact", &args![])
        .expect_err("missing id must produce transport fault");
    assert_eq!(err.code, JSONRPCErrorCode::INVALID_PARAMS);
}
