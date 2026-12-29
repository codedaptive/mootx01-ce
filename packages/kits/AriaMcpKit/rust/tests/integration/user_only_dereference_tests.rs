// codechi:test rit
use std::collections::BTreeMap;

use aria_mcp::{
    community_handler::{AuthenticatedLane, ManagerLaneCapability},
    estate_registry::EstateRegistry,
    estate_posture::EstatePosture,
};
use locus_kit::{adjectives::{AdjectiveSensitivity, State, Trust}, recall_trace_item::RecallTraceItem};
use persistence_kit::{Column, StoragePredicate, types::TypedValue};
use serde_json::json;
use uuid::Uuid;

use crate::first_party_call_support::{args, call, filed_memory};
use crate::test_support::SelectedV2Session;

/// A filed memory surfaced by a search on `lane` (the public lane when
/// `None`), and a fresh unused recall trace naming it.
fn surfaced(identity: &str, lane: Option<&AuthenticatedLane>) -> (SelectedV2Session, String, String) {
    surfaced_with_posture(identity, lane, EstatePosture::Live)
}

fn surfaced_with_posture(identity: &str, lane: Option<&AuthenticatedLane>, posture: EstatePosture) -> (SelectedV2Session, String, String) {
    let mut registry = EstateRegistry::new_inmemory();
    registry.server_identity = identity.to_owned();
    let mut session = SelectedV2Session::new(registry);
    let id = filed_memory(&session, "reward trace singular observation", "reward");
    session.dispatcher = session.dispatcher.with_posture(posture);
    let search = call(&session, lane, "moot_memory_search", json!({"query": "reward trace singular observation"}));
    let rows = search["structuredContent"]["data"]["results"].as_array().unwrap();
    assert!(rows.iter().any(|row| row["memory_id"] == id), "{search}");
    let trace_id = Uuid::new_v4().to_string();
    let now = persistence_kit::timestamp::format_iso8601(aria_mcp::dispatch::wall_now());
    session.default.store.insert_recall_trace(&RecallTraceItem::new(&trace_id, &id, &now, None, 0)).unwrap();
    assert!(!session.default.store.get_recall_trace(&trace_id).unwrap().unwrap().used());
    (session, id, trace_id)
}

fn set_bitmap(session: &SelectedV2Session, id: &str, bitmap: i64) {
    let storage = session.coord.lock().unwrap().migration_storage(&session.default.handle).unwrap();
    storage.row_store().update("drawers", BTreeMap::from([("adjectiveBitmap".to_owned(), TypedValue::Bitmap(bitmap))]),
        &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(id.to_owned()))).unwrap();
}

#[test]
fn first_party_memory_get_after_search_records_one() {
    let lane = AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing());
    let (session, id, trace) = surfaced("mootx01", Some(&lane));
    let reply = call(&session, Some(&lane), "moot_memory_get", json!({"memory_id": id}));
    assert_eq!(reply["isError"], false, "{reply}");
    assert!(session.default.store.get_recall_trace(&trace).unwrap().unwrap().used());
}

#[test]
fn first_party_memory_get_after_search_frozen_records_none() {
    let lane = AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing());
    let (session, id, trace) = surfaced_with_posture("mootx01", Some(&lane), EstatePosture::Frozen);
    let reply = call(&session, Some(&lane), "moot_memory_get", json!({"memory_id": id}));
    assert_eq!(reply["isError"], false, "{reply}");
    assert!(!session.default.store.get_recall_trace(&trace).unwrap().unwrap().used());
}

#[test]
fn trusted_user_accept_of_proposal_is_accepted_records_one() {
    let lane = AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing());
    let (session, id, trace) = surfaced("mootx01", Some(&lane));
    let drawer = session.default.store.get_drawer(&id).unwrap().unwrap();
    set_bitmap(&session, &id, (drawer.adjective_bitmap & !(63 | (63 << 18)))
        | State::Active.raw_value() | (Trust::Proposed.raw_value() << 18));
    let before = session.default.store.get_drawer(&id).unwrap().unwrap();
    assert_eq!(before.state(), State::Active);
    let reply = call(&session, Some(&lane), "moot_update_memory", json!({"memory_id": id, "mutation": "accept"}));
    assert_eq!(reply["isError"], false, "{reply}");
    // An update confirms with no data (R-370); the stored state below proves the accept.
    assert_eq!(reply["structuredContent"]["data"], json!({}), "{reply}");
    assert_eq!(reply["content"][0]["text"], "Updated memory.", "{reply}");
    assert_eq!(session.default.store.get_drawer(&id).unwrap().unwrap().state(), State::Accepted);
    assert!(session.default.store.get_recall_trace(&trace).unwrap().unwrap().used());
}

#[test]
fn user_only_dereference_refused_accept_records_none() {
    let (session, id, trace) = surfaced("model-reviewer", None);
    let drawer = session.default.store.get_drawer(&id).unwrap().unwrap();
    set_bitmap(&session, &id, (drawer.adjective_bitmap & !(63 | (63 << 18)))
        | State::Active.raw_value() | (Trust::Proposed.raw_value() << 18));
    let before = session.default.store.get_drawer(&id).unwrap().unwrap();
    assert_eq!(before.state(), State::Active);
    let reply = session.call("moot_update_memory", &args(json!({"memory_id": id, "mutation": "accept"}))).unwrap();
    assert_eq!(reply["isError"], true);
    assert_eq!(reply["structuredContent"]["error"]["message"], "Memory acceptance is user-only: the authenticated caller may not use mutation 'accept'.");
    assert!(!session.default.store.get_recall_trace(&trace).unwrap().unwrap().used());
    let after = session.default.store.get_drawer(&id).unwrap().unwrap();
    assert_eq!(after.state(), State::Active);
    assert_eq!(after.adjective_bitmap, before.adjective_bitmap);
    assert_eq!(after.provenance, before.provenance);
    assert!(!after.is_user_confirmed());
}

#[test]
fn user_only_dereference_refused_confirm_of_proposal_records_one() {
    for (tool, path) in [("moot_update_memory", "$.mutation"), ("moot_confirm_memory", "$.memory_id")] {
        let (session, id, trace) = surfaced("model-reviewer", None);
        let drawer = session.default.store.get_drawer(&id).unwrap().unwrap();
        set_bitmap(&session, &id, (drawer.adjective_bitmap & !(63 | (63 << 18)))
            | State::Pending.raw_value() | (Trust::Proposed.raw_value() << 18));
        let before = session.default.store.get_drawer(&id).unwrap().unwrap();
        assert_eq!(before.state(), State::Pending);
        let input = if tool == "moot_update_memory" {
            json!({"memory_id": id, "mutation": "confirm"})
        } else {
            json!({"memory_id": id})
        };
        let reply = session.call(tool, &args(input)).unwrap();
        assert_eq!(reply["isError"], true, "{tool}: {reply}");
        assert_eq!(reply["structuredContent"]["error"]["message"], "Confirming a proposed memory is user-only: the authenticated caller may confirm only a memory that is not a proposal.");
        assert_eq!(reply["structuredContent"]["error"]["data"]["path"], path);
        assert!(session.default.store.get_recall_trace(&trace).unwrap().unwrap().used());
        let after = session.default.store.get_drawer(&id).unwrap().unwrap();
        assert_eq!(after.state(), State::Pending);
        assert_eq!(after.adjective_bitmap, before.adjective_bitmap);
        assert_eq!(after.provenance, before.provenance);
        assert!(!after.is_user_confirmed());
    }
}

#[test]
fn user_only_dereference_missing_or_above_ceiling_records_none() {
    for tool in ["moot_update_memory", "moot_confirm_memory"] {
        for missing in [true, false] {
            let (session, id, trace) = surfaced("model-reviewer", None);
            if missing {
                let storage = session.coord.lock().unwrap().migration_storage(&session.default.handle).unwrap();
                assert_eq!(storage.row_store().delete("drawers", &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(id.clone()))).unwrap(), 1);
            } else {
                let drawer = session.default.store.get_drawer(&id).unwrap().unwrap();
                set_bitmap(&session, &id, (drawer.adjective_bitmap & !(63 | (63 << 6) | (63 << 18)))
                    | State::Pending.raw_value() | (AdjectiveSensitivity::Restricted.raw_value() << 6)
                    | (Trust::Proposed.raw_value() << 18));
                assert_eq!(session.default.store.get_drawer(&id).unwrap().unwrap().state(), State::Pending);
            }
            let before = session.default.store.get_drawer(&id).unwrap();
            let input = if tool == "moot_update_memory" {
                json!({"memory_id": id, "mutation": "confirm"})
            } else {
                json!({"memory_id": id})
            };
            let reply = session.call(tool, &args(input)).unwrap();
            assert_eq!(reply["isError"], true, "{tool}, missing={missing}: {reply}");
            assert_eq!(reply["structuredContent"]["error"]["code"], "memory_not_found");
            assert_ne!(reply["structuredContent"]["error"]["message"], "Confirming a proposed memory is user-only: the authenticated caller may confirm only a memory that is not a proposal.");
            assert!(!session.default.store.get_recall_trace(&trace).unwrap().unwrap().used());
            if !missing {
                let before = before.unwrap();
                let after = session.default.store.get_drawer(&id).unwrap().unwrap();
                assert_eq!(after.state(), State::Pending);
                assert_eq!(after.adjective_bitmap, before.adjective_bitmap);
                assert_eq!(after.provenance, before.provenance);
                assert!(!after.is_user_confirmed());
            }
        }
    }
}
