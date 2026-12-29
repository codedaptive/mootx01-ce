// codechi:test rit
//! `moot_review_tunnel` endorse through the selected coordinator.

use aria_mcp::{dispatcher::Dispatcher, estate_registry::EstateRegistry};

use super::contradictions_support::call;

#[test]
fn v2_review_tunnel_endorse_uses_the_selected_coordinator_ladder() {
    use locus_kit::{
        frames::TunnelCaptureFrame,
        tunnel_operational::TunnelLifecycle,
    };

    let registry = EstateRegistry::new_inmemory();
    let mut frame = TunnelCaptureFrame::new(
        "Lab", "source", "Lab", "target", "tier3:value-divergence@test", "fixture",
    );
    frame.lifecycle = TunnelLifecycle::Proposed;
    let tunnel = registry.coord.lock().unwrap()
        .estate_for(&registry.default.handle).expect("selected estate")
        .capture_tunnel(frame, 1_700_000_000_123).expect("proposed tunnel");
    let tunnel_id = tunnel.id.to_lowercase();
    let dispatcher = Dispatcher::new(
        registry, "ARIA_MCP_Rust", "test", "test-serial", None,
    );

    let endorsed = call(&dispatcher, "moot_review_tunnel", serde_json::json!({
        "tunnel_id": tunnel_id, "decision": "endorse"
    }));
    assert_eq!(endorsed["result"]["isError"], false, "{endorsed}");
    // The reply names no tunnel id: the caller sent it.
    assert_eq!(endorsed["result"]["structuredContent"]["data"], serde_json::json!({
        "new_endorser": true,
        "distinct_endorsers": 1,
        "contested": false,
    }));
}
