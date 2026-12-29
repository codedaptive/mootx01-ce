// codechi:test rit
use std::collections::BTreeMap;

use aria_mcp::estate_registry::EstateRegistry;
use serving_lib::JsonValue;

use crate::test_support::SelectedV2Session;

#[test]
fn user_only_wire_review_agent_cannot_accept() {
    let mut registry = EstateRegistry::new_inmemory();
    registry.server_identity = "model-reviewer".to_owned();
    let session = SelectedV2Session::new(registry);
    let help = session.call("moot_help", &BTreeMap::new()).expect("help");
    let help_meta = &help["structuredContent"]["meta"];
    assert!(help_meta["build_id"].is_string() && help_meta["capability_digest"].is_string());
    let from = capture_active(&session, "agent review source");
    let to = capture_active(&session, "agent review target");
    let link = session.call("moot_link_memories", &BTreeMap::from([
        ("from_id".to_owned(), JsonValue::String(from)),
        ("to_id".to_owned(), JsonValue::String(to)),
        ("relationship".to_owned(), JsonValue::String("supports".to_owned())),
        ("proposed".to_owned(), JsonValue::Bool(true)),
    ])).expect("proposed link call");
    assert_eq!(link["isError"], false, "{link}");
    // The call sent `proposed`, so the reply carries no lifecycle (R-370); the
    // text says the tunnel was proposed.
    assert!(link["structuredContent"]["data"].get("lifecycle").is_none(), "{link}");
    let tunnel_id = link["structuredContent"]["data"]["tunnel_id"].as_str().unwrap();
    assert_eq!(link["content"][0]["text"], format!("Proposed tunnel {tunnel_id}; review it with moot_review_tunnel."), "{link}");
    let refusal = session.call("moot_review_tunnel", &BTreeMap::from([
        ("tunnel_id".to_owned(), JsonValue::String(tunnel_id.to_owned())),
        ("decision".to_owned(), JsonValue::String("accept".to_owned())),
    ])).expect("review refusal is a tool result");

    let proposals = session.call("moot_connection_proposals", &BTreeMap::new())
        .expect("read proposed connections");
    assert_eq!(proposals["isError"], false, "{proposals}");
    let edges = proposals["structuredContent"]["data"]["edges"].as_array().unwrap();
    assert_eq!(edges.len(), 1, "{proposals}");
    assert_eq!(edges[0]["lifecycle"], "proposed", "{proposals}");
    assert_eq!(refusal["isError"], true, "{refusal}");
    assert_eq!(refusal["structuredContent"]["meta"], serde_json::json!({
        "build_id": help_meta["build_id"], "capability_digest": help_meta["capability_digest"],
        "effect": "write", "completeness": "incomplete"
    }), "{refusal}");
    assert_eq!(refusal["content"][0]["text"], "Edge activation is user-only: the authenticated reviewer may use 'endorse' or 'reject'.");
    assert_eq!(refusal["structuredContent"]["error"], serde_json::json!({
        "code": "invalid_argument",
        "message": "Edge activation is user-only: the authenticated reviewer may use 'endorse' or 'reject'.",
        "retryable": false,
        "data": {
            "code": "invalid_argument",
            "path": "$.decision",
            "message": "Edge activation is user-only: the authenticated reviewer may use 'endorse' or 'reject'.",
            "allowed": ["endorse", "reject"]
        }
    }), "{refusal}");
}

/// Captures an active drawer through the direct GLK seam and returns its id.
fn capture_active(session: &SelectedV2Session, content: &str) -> String {
    use locus_kit::default_wings::DEFAULT_WING_NAME;
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::CaptureFrame;
    let mut frame = CaptureFrame::new(content, CaptureChannel::Actuator, "mutation-refusal-tests",
        LatticeAnchor::udc("000"), "mutation-refusal-tests", "default");
    frame.wing = Some(DEFAULT_WING_NAME.to_string());
    let coord = session.coord.lock().unwrap();
    coord.capture(&session.default.handle, frame, aria_mcp::dispatch::wall_now())
        .expect("direct capture must succeed").id
}
