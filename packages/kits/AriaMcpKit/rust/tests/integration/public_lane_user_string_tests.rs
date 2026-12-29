// codechi:test rit
use aria_mcp::{
    community_handler::{AuthenticatedLane, ManagerLaneCapability},
    estate_registry::EstateRegistry,
    first_party_provider,
};
use serving_lib::{JSONRPCRequest, ResponsePayload};
use locus_kit::{
    adjectives::{State, Trust},
    drawer_operational::CaptureChannel,
    estate_types::LatticeAnchor,
    frames::CaptureFrame,
    tunnel_operational::TunnelLifecycle,
};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::test_support::SelectedV2Session;

fn session() -> SelectedV2Session {
    let mut registry = EstateRegistry::new_inmemory();
    registry.server_identity = "user".to_owned();
    SelectedV2Session::new(registry)
}

fn call(session: &SelectedV2Session, manager: bool, name: &str, arguments: Value) -> Value {
    let mut params = json!({"name": name, "arguments": arguments});
    if manager { params["first_party_provider"] = first_party_provider::compatibility(); }
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(json!({"jsonrpc":"2.0", "id":1,
        "method":"tools/call", "params":params})).unwrap()).unwrap();
    let response = if manager {
        session.dispatcher.handle_authenticated(&request,
            &AuthenticatedLane::manager_session(&ManagerLaneCapability::for_testing())).unwrap()
    } else {
        session.dispatcher.handle(&request)
    };
    let ResponsePayload::Result(result) = response.payload else { panic!("{name}: {:?}", response.payload) };
    let result = serving_lib::to_sj(result);
    result
}

fn capture(session: &SelectedV2Session, text: &str) -> String {
    let frame = CaptureFrame::new(text, CaptureChannel::Actuator, "test",
        LatticeAnchor::udc("000"), "test", "default");
    session.coord.lock().unwrap().capture(&session.default.handle, frame,
        aria_mcp::dispatch::wall_now()).unwrap().id
}

fn proposal(session: &SelectedV2Session, state: State) -> String {
    let id = capture(session, "identity proposal");
    let mut drawer = session.default.store.get_drawer(&id).unwrap().unwrap();
    drawer.id = Uuid::new_v4().to_string();
    drawer.lineage_id = Uuid::new_v4();
    drawer.adjective_bitmap = (drawer.adjective_bitmap & !(63 | (63 << 18)))
        | state.raw_value() | (Trust::Proposed.raw_value() << 18);
    session.default.store.add_drawer(&drawer, aria_mcp::dispatch::wall_now()).unwrap();
    drawer.id
}

fn memory_case(manager: bool, tool: &str, mutation: Option<&str>) {
    let session = session();
    let accept = mutation == Some("accept");
    let id = proposal(&session, if accept { State::Active } else { State::Pending });
    let before = session.default.store.get_drawer(&id).unwrap().unwrap();
    let mut arguments = json!({"memory_id": id});
    if let Some(mutation) = mutation { arguments["mutation"] = json!(mutation); }
    let reply = call(&session, manager, tool, arguments);
    let after = session.default.store.get_drawer(&id).unwrap().unwrap();
    if manager {
        assert_eq!(reply["isError"], false, "{reply}");
        assert_eq!(reply["structuredContent"]["data"], json!({}));
        if accept { assert_eq!(after.state(), State::Accepted); }
        else { assert!(after.is_user_confirmed()); }
    } else {
        let message = if accept {
            "Memory acceptance is user-only: the authenticated caller may not use mutation 'accept'."
        } else {
            "Confirming a proposed memory is user-only: the authenticated caller may confirm only a memory that is not a proposal."
        };
        assert_eq!(reply["isError"], true, "{reply}");
        assert_eq!(reply["structuredContent"]["error"]["code"], "invalid_argument");
        assert_eq!(reply["structuredContent"]["error"]["message"], message);
        assert_eq!(after, before);
    }
}

fn review_case(manager: bool, decision: &str) {
    let session = session();
    let from = capture(&session, "identity review source");
    let to = capture(&session, "identity review target");
    let link = call(&session, false, "moot_link_memories", json!({
        "from_id":from, "to_id":to, "relationship":"supports", "proposed":true
    }));
    assert_eq!(link["isError"], false, "{link}");
    let id = link["structuredContent"]["data"]["tunnel_id"].as_str().unwrap();
    let reply = call(&session, manager, "moot_review_tunnel", json!({"tunnel_id":id, "decision":decision}));
    let tunnel = session.default.store.get_tunnel(id).unwrap().unwrap();
    if manager {
        assert_eq!(reply["isError"], false, "{reply}");
        assert_eq!(reply["structuredContent"]["data"], json!({}));
        assert_eq!(reply["content"][0]["text"], "Reviewed tunnel.");
        if decision == "accept" { assert_eq!(tunnel.lifecycle(), TunnelLifecycle::Active); }
    } else if decision == "accept" {
        assert_eq!(reply["isError"], true, "{reply}");
        assert_eq!(reply["structuredContent"]["error"]["code"], "invalid_argument");
        assert_eq!(reply["structuredContent"]["error"]["message"],
            "Edge activation is user-only: the authenticated reviewer may use 'endorse' or 'reject'.");
        assert_eq!(tunnel.lifecycle(), TunnelLifecycle::Proposed);
    } else {
        assert_eq!(reply["isError"], false, "{reply}");
        assert_eq!(reply["content"][0]["text"], "Recorded an objection to the tunnel.");
        assert_eq!(reply["structuredContent"]["data"], json!({"withdrawn":true, "contested":false}));
    }
}

// Separate harness tests make each lane/operation row independently reportable.
macro_rules! rows {
    ($($public:ident, $manager:ident => $body:ident($($arg:expr),*);)*) => {$ (
        #[test] fn $public() { $body(false, $($arg),*); }
        #[test] fn $manager() { $body(true, $($arg),*); }
    )*};
}
rows! {
    user_string_lane_accept_is_refused_public, user_string_lane_accept_is_refused_manager
        => memory_case("moot_update_memory", Some("accept"));
    user_string_lane_confirm_proposal_is_refused_update_public,
    user_string_lane_confirm_proposal_is_refused_update_manager
        => memory_case("moot_update_memory", Some("confirm"));
    user_string_lane_confirm_proposal_is_refused_confirm_public,
    user_string_lane_confirm_proposal_is_refused_confirm_manager
        => memory_case("moot_confirm_memory", None);
    user_string_lane_review_accept_is_refused_public, user_string_lane_review_accept_is_refused_manager
        => review_case("accept");
    user_string_lane_review_reject_is_an_objection_public,
    user_string_lane_review_reject_is_an_objection_manager
        => review_case("reject");
}
