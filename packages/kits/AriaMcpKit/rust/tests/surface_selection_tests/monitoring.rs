// codechi:test zit
//! The typed MonitoringControl read seam, argument rejection and the frozen
//! posture.

use std::sync::{atomic::Ordering, Arc};
use std::{fs, path::Path};

use aria_mcp::{dispatcher::Dispatcher, estate_posture::EstatePosture, estate_registry::EstateRegistry};

use crate::dispatch_support::{v2_dispatcher, MonitoringProbe};

use super::contradictions_support::call;
use super::support::vector;

fn shared_vectors() -> serde_json::Value {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR")
        .expect("CARGO_MANIFEST_DIR must be set during cargo test");
    let fixture_path = Path::new(&manifest_dir)
        .parent()
        .expect("rust manifest must sit beneath AriaMcpKit")
        .join("Tests/Conformance/aria_v2_mission01_vectors.json");
    let raw = fs::read_to_string(&fixture_path)
        .unwrap_or_else(|error| panic!("read shared ARIA v2 vectors at {}: {error}", fixture_path.display()));
    serde_json::from_str(&raw).expect("shared ARIA v2 vectors must be valid JSON")
}

#[test]
fn v2_preserves_mission01_monitoring_semantics_with_v2_effect_vocabulary() {
    let fixture = shared_vectors();
    let probe = Arc::new(MonitoringProbe::enabled());
    let dispatcher = v2_dispatcher(Arc::clone(&probe));

    let enabled = vector(&fixture, "enabled_monitoring_inspection");
    let enabled_result = call(
        &dispatcher,
        enabled["request"]["name"].as_str().expect("enabled tool name"),
        enabled["request"]["arguments"].clone(),
    );
    assert_eq!(enabled_result["result"]["structuredContent"]["data"]["monitoring"], "enabled");
    assert_eq!(enabled_result["result"]["structuredContent"]["meta"]["effect"], "read");
    assert_eq!(probe.reads.load(Ordering::SeqCst), 1);
    assert_eq!(probe.writes.load(Ordering::SeqCst), 0);

    let unavailable = vector(&fixture, "unavailable_monitoring_inspection");
    let unavailable_dispatcher = Dispatcher::new(
        EstateRegistry::new_inmemory(), "ARIA_MCP_Rust", "test", "test-serial", None,
    );
    let unavailable_result = call(
        &unavailable_dispatcher,
        unavailable["request"]["name"].as_str().expect("unavailable tool name"),
        unavailable["request"]["arguments"].clone(),
    );
    assert_eq!(unavailable_result["result"]["structuredContent"]["data"]["monitoring"], "unavailable");
    assert_eq!(unavailable_result["result"]["structuredContent"]["meta"]["effect"], "read");

    for name in ["non_object_arguments_are_invalid", "enabled_argument_is_invalid_for_inspection"] {
        let entry = vector(&fixture, name);
        let response = call(
            &dispatcher,
            entry["request"]["name"].as_str().expect("vector tool name"),
            entry["request"]["arguments"].clone(),
        );
        assert_eq!(response["error"], entry["expected_jsonrpc_error"], "vector mismatch: {name}");
    }
    assert_eq!(probe.reads.load(Ordering::SeqCst), 1);
    assert_eq!(probe.writes.load(Ordering::SeqCst), 0);
}

#[test]
fn v2_rejects_inactive_names_and_arguments_before_any_control_call() {
    let probe = Arc::new(MonitoringProbe::enabled());
    let dispatcher = v2_dispatcher(Arc::clone(&probe));

    for args in [serde_json::json!({}), serde_json::json!({"teachme": true})] {
        let inactive = call(&dispatcher, "moot_federated_search", args);
        assert_eq!(
            inactive["error"]["code"], -32601,
            "inactive v1 tool must reject: {inactive}"
        );
    }

    for args in [
        serde_json::json!({"enabled": false}),
        serde_json::json!({"unknown": true}),
    ] {
        let rejected = call(&dispatcher, "moot_monitoring_status", args);
        assert_eq!(
            rejected["error"]["code"], -32602,
            "v2 argument must reject: {rejected}"
        );
        assert_eq!(rejected["error"]["data"]["code"], "invalid_argument");
    }

    assert_eq!(probe.reads.load(Ordering::SeqCst), 0);
    assert_eq!(probe.writes.load(Ordering::SeqCst), 0);
}

#[test]
fn frozen_v2_file_refuses_before_writing() {
    let probe = Arc::new(MonitoringProbe::enabled());
    let dispatcher = v2_dispatcher(probe).with_posture(EstatePosture::Frozen);
    let refused = call(&dispatcher, "moot_file_memory", serde_json::json!({
        "content":"must not land", "subject":"must not land", "location":"frozen"
    }));
    assert_eq!(refused["result"]["isError"], true, "{refused}");
    assert_eq!(refused["result"]["structuredContent"]["error"]["code"], "estate_frozen");
}

#[test]
fn v2_monitoring_inspection_is_read_only_when_frozen() {
    let probe = Arc::new(MonitoringProbe::enabled());
    let dispatcher = v2_dispatcher(Arc::clone(&probe)).with_posture(EstatePosture::Frozen);
    let response = call(&dispatcher, "moot_monitoring_status", serde_json::json!({}));

    assert_eq!(
        response["result"]["isError"], false,
        "frozen inspection must proceed: {response}"
    );
    assert_eq!(
        response["result"]["structuredContent"]["data"]["monitoring"],
        "enabled"
    );
    assert_eq!(probe.reads.load(Ordering::SeqCst), 1);
    assert_eq!(probe.writes.load(Ordering::SeqCst), 0);
}

#[test]
fn v2_monitoring_set_writes_only_when_live_and_returns_confirmed_state() {
    let live_probe = Arc::new(MonitoringProbe::enabled());
    let live = v2_dispatcher(Arc::clone(&live_probe));
    let written = call(&live, "moot_monitoring_set", serde_json::json!({"enabled":false}));
    assert_eq!(written["result"]["structuredContent"]["data"], serde_json::json!({}));
    assert_eq!(written["result"]["content"][0]["text"], "Monitoring saved.");
    assert_eq!(written["result"]["structuredContent"]["meta"]["effect"], "write");
    assert_eq!(live_probe.reads.load(Ordering::SeqCst), 1);
    assert_eq!(live_probe.writes.load(Ordering::SeqCst), 1);

    let frozen_probe = Arc::new(MonitoringProbe::enabled());
    let frozen = v2_dispatcher(Arc::clone(&frozen_probe)).with_posture(EstatePosture::Frozen);
    let refused = call(&frozen, "moot_monitoring_set", serde_json::json!({"enabled":false}));
    assert_eq!(refused["result"]["structuredContent"]["error"]["code"], "estate_frozen");
    assert_eq!(frozen_probe.reads.load(Ordering::SeqCst), 0);
    assert_eq!(frozen_probe.writes.load(Ordering::SeqCst), 0);
}
