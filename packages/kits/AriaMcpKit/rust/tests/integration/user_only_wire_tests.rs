// codechi:test rit
use std::collections::BTreeMap;

use aria_mcp::estate_registry::EstateRegistry;
use serving_lib::JsonValue;
use locus_kit::{adjectives::{State, Trust}, drawer_operational::CaptureChannel, estate_types::LatticeAnchor, frames::CaptureFrame};
use serde_json::json;
use uuid::Uuid;

use crate::test_support::SelectedV2Session;

fn session_with_proposal(state: State) -> (SelectedV2Session, String) {
    let mut registry = EstateRegistry::new_inmemory();
    registry.server_identity = "model-reviewer".to_owned();
    let session = SelectedV2Session::new(registry);
    let frame = CaptureFrame::new("user-only proposal", CaptureChannel::Actuator, "test",
        LatticeAnchor::udc("000"), "test", "default");
    let active = session.coord.lock().unwrap().capture(&session.default.handle, frame, aria_mcp::dispatch::wall_now()).unwrap().id;
    let mut drawer = session.default.store.get_drawer(&active).unwrap().unwrap();
    drawer.id = Uuid::new_v4().to_string();
    drawer.lineage_id = Uuid::new_v4();
    drawer.adjective_bitmap = (drawer.adjective_bitmap & !(63 | (63 << 18)))
        | state.raw_value() | (Trust::Proposed.raw_value() << 18);
    session.default.store.add_drawer(&drawer, aria_mcp::dispatch::wall_now()).unwrap();
    (session, drawer.id)
}

fn args(value: serde_json::Value) -> BTreeMap<String, JsonValue> {
    serving_lib::JsonValue::try_from(value).ok().and_then(|value| value.as_object().cloned()).unwrap()
}

#[test]
fn user_only_wire_update_accept_has_refusal_data() {
    let (session, id) = session_with_proposal(State::Active);
    let help = session.call("moot_help", &BTreeMap::new()).expect("help");
    let help_meta = &help["structuredContent"]["meta"];
    assert!(help_meta["build_id"].is_string() && help_meta["capability_digest"].is_string());
    let before = session.default.store.get_drawer(&id).unwrap().unwrap();
    assert_eq!(before.state(), State::Active);
    let error = session.call("moot_update_memory", &args(json!({"memory_id": id, "mutation": "accept"})))
        .expect("accept refusal must be a tool result");
    assert_eq!(error["isError"], true);
    assert_eq!(error["structuredContent"]["meta"], json!({
        "build_id": help_meta["build_id"], "capability_digest": help_meta["capability_digest"],
        "effect": "write", "completeness": "incomplete"
    }));
    assert_eq!(error["content"][0]["text"], "Memory acceptance is user-only: the authenticated caller may not use mutation 'accept'.");
    assert_eq!(error["structuredContent"]["error"], json!({"code": "invalid_argument", "message": "Memory acceptance is user-only: the authenticated caller may not use mutation 'accept'.", "retryable": false, "data": {"code": "invalid_argument", "path": "$.mutation", "message": "Memory acceptance is user-only: the authenticated caller may not use mutation 'accept'."}}));
    let after = session.default.store.get_drawer(&id).unwrap().unwrap();
    assert_eq!(after.state(), State::Active);
    assert_eq!(after.adjective_bitmap, before.adjective_bitmap);
    assert_eq!(after.provenance, before.provenance);
    assert!(!after.is_user_confirmed());
}

#[test]
fn user_only_wire_update_confirm_proposal_has_refusal_data() {
    let (session, id) = session_with_proposal(State::Pending);
    let help = session.call("moot_help", &BTreeMap::new()).expect("help");
    let help_meta = &help["structuredContent"]["meta"];
    assert!(help_meta["build_id"].is_string() && help_meta["capability_digest"].is_string());
    let before = session.default.store.get_drawer(&id).unwrap().unwrap();
    let error = session.call("moot_update_memory", &args(json!({"memory_id": id, "mutation": "confirm"})))
        .expect("confirm refusal must be a tool result");
    assert_eq!(error["isError"], true);
    assert_eq!(error["structuredContent"]["meta"], json!({
        "build_id": help_meta["build_id"], "capability_digest": help_meta["capability_digest"],
        "effect": "write", "completeness": "incomplete"
    }));
    assert_eq!(error["content"][0]["text"], "Confirming a proposed memory is user-only: the authenticated caller may confirm only a memory that is not a proposal.");
    assert_eq!(error["structuredContent"]["error"], json!({"code": "invalid_argument", "message": "Confirming a proposed memory is user-only: the authenticated caller may confirm only a memory that is not a proposal.", "retryable": false, "data": {"code": "invalid_argument", "path": "$.mutation", "message": "Confirming a proposed memory is user-only: the authenticated caller may confirm only a memory that is not a proposal."}}));
    let after = session.default.store.get_drawer(&id).unwrap().unwrap();
    assert_eq!(after.state(), State::Pending);
    assert_eq!(after.adjective_bitmap, before.adjective_bitmap);
    assert_eq!(after.provenance, before.provenance);
    assert!(!after.is_user_confirmed());
}

#[test]
fn user_only_wire_confirm_proposal_has_refusal_data() {
    let (session, id) = session_with_proposal(State::Pending);
    let help = session.call("moot_help", &BTreeMap::new()).expect("help");
    let help_meta = &help["structuredContent"]["meta"];
    assert!(help_meta["build_id"].is_string() && help_meta["capability_digest"].is_string());
    let before = session.default.store.get_drawer(&id).unwrap().unwrap();
    let error = session.call("moot_confirm_memory", &args(json!({"memory_id": id})))
        .expect("confirm refusal must be a tool result");
    assert_eq!(error["isError"], true);
    assert_eq!(error["structuredContent"]["meta"], json!({
        "build_id": help_meta["build_id"], "capability_digest": help_meta["capability_digest"],
        "effect": "write", "completeness": "incomplete"
    }));
    assert_eq!(error["content"][0]["text"], "Confirming a proposed memory is user-only: the authenticated caller may confirm only a memory that is not a proposal.");
    assert_eq!(error["structuredContent"]["error"], json!({"code": "invalid_argument", "message": "Confirming a proposed memory is user-only: the authenticated caller may confirm only a memory that is not a proposal.", "retryable": false, "data": {"code": "invalid_argument", "path": "$.memory_id", "message": "Confirming a proposed memory is user-only: the authenticated caller may confirm only a memory that is not a proposal."}}));
    let after = session.default.store.get_drawer(&id).unwrap().unwrap();
    assert_eq!(after.state(), State::Pending);
    assert_eq!(after.adjective_bitmap, before.adjective_bitmap);
    assert_eq!(after.provenance, before.provenance);
    assert!(!after.is_user_confirmed());
}
