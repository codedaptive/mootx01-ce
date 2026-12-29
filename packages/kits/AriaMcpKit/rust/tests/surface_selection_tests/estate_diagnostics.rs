// codechi:test zit
//! The estate diagnostics are direct read-only operations.

use std::sync::Arc;

use aria_mcp::estate_posture::EstatePosture;

use crate::dispatch_support::{v2_dispatcher, MonitoringProbe};

use super::contradictions_support::call;

#[test]
fn v2_estate_diagnostics_are_direct_read_only_selected_operations() {
    let dispatcher = v2_dispatcher(Arc::new(MonitoringProbe::enabled()));
    let ping = call(&dispatcher, "moot_estate_ping", serde_json::json!({}));
    assert_eq!(ping["result"]["isError"], false, "{ping}");
    assert_eq!(ping["result"]["structuredContent"]["data"]["state"], "mounted");
    assert_eq!(ping["result"]["structuredContent"]["meta"]["effect"], "read");

    let drain = call(&dispatcher, "moot_drain_status", serde_json::json!({}));
    assert_eq!(drain["result"]["isError"], false, "{drain}");
    assert!(drain["result"]["structuredContent"]["data"]["drains"].is_array());

    let rebuild = call(&dispatcher, "moot_rebuild_status", serde_json::json!({}));
    assert_eq!(rebuild["result"]["isError"], false, "{rebuild}");
    assert!(matches!(rebuild["result"]["structuredContent"]["data"]["state"].as_str(), Some("idle") | Some("running")));

    for name in ["moot_estate_status", "moot_estate_map", "moot_timing_report"] {
        let response = call(&dispatcher, name, serde_json::json!({}));
        assert_eq!(response["result"]["isError"], false, "{name}: {response}");
    }

    let invalid = call(&dispatcher, "moot_estate_ping", serde_json::json!({"estate_id":7}));
    assert_eq!(invalid["error"]["code"], -32602);
    assert_eq!(invalid["error"]["data"]["code"], "invalid_argument");
    assert_eq!(invalid["error"]["data"]["correction"], "Provide estate_id as a string.");

    let unavailable = call(&dispatcher, "moot_estate_ping", serde_json::json!({
        "estate_id":"aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa"
    }));
    assert_eq!(unavailable["result"]["structuredContent"]["error"]["code"], "estate_unavailable");

    let frozen = v2_dispatcher(Arc::new(MonitoringProbe::enabled())).with_posture(EstatePosture::Frozen);
    let frozen_ping = call(&frozen, "moot_estate_ping", serde_json::json!({}));
    assert_eq!(frozen_ping["result"]["isError"], false, "frozen inspection must proceed: {frozen_ping}");
}
