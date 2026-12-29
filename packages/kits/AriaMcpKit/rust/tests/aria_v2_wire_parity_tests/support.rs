//! Shared setup for the wire parity pieces: the JSON-RPC call helper, envelope
//! readers, the filing and linking helpers, and drawer seeds.

use aria_mcp::{
    dispatcher::Dispatcher,
    estate_registry::EstateRegistry,
};
use serving_lib::JSONRPCRequest;
use locus_kit::{
    drawer_operational::CaptureChannel,
    estate_types::LatticeAnchor,
    frames::CaptureFrame,
};
use serde_json::json;

pub(super) fn call(dispatcher: &Dispatcher, tool: &str, arguments: serde_json::Value) -> serde_json::Value {
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": { "name": tool, "arguments": arguments }
    })).unwrap()).expect("test request must decode");
    serde_json::from_slice::<serde_json::Value>(&dispatcher.handle(&request).encoded()).expect("response must serialize")
}

pub(super) fn data(result: &serde_json::Value) -> &serde_json::Value {
    &result["result"]["structuredContent"]["data"]
}

pub(super) fn is_success(result: &serde_json::Value) -> bool {
    result["result"]["isError"] == serde_json::json!(false)
}

pub(super) fn file_api(dispatcher: &Dispatcher, content: &str, sensitivity: Option<&str>) -> String {
    let mut args = json!({ "content": content, "subject": content, "location": "wire-parity-tests" });
    if let Some(s) = sensitivity {
        args["sensitivity"] = json!(s);
    }
    let result = call(dispatcher, "moot_file_memory", args);
    assert!(is_success(&result), "file_memory must succeed: {result}");
    data(&result)["memory_id"].as_str().expect("memory_id").to_owned()
}

pub(super) fn link_api(dispatcher: &Dispatcher, from: &str, to: &str, relationship: &str) {
    let result = call(dispatcher, "moot_link_memories", json!({
        "from_id": from, "to_id": to, "relationship": relationship,
    }));
    assert!(is_success(&result), "link must succeed for {relationship}: {result}");
}

pub(super) fn get_full(dispatcher: &Dispatcher, memory_id: &str) -> serde_json::Value {
    let result = call(dispatcher, "moot_memory_get", json!({
        "memory_id": memory_id, "depth": "full",
    }));
    assert!(is_success(&result), "memory_get must succeed: {result}");
    data(&result)["memories"][0].clone()
}

pub(super) fn get_depth(dispatcher: &Dispatcher, memory_id: &str, depth: &str) -> serde_json::Value {
    let result = call(dispatcher, "moot_memory_get", json!({
        "memory_id": memory_id, "depth": depth,
    }));
    assert!(is_success(&result), "memory_get at {depth} must succeed: {result}");
    data(&result)["memories"][0].clone()
}

pub(super) fn seed_normal(registry: &EstateRegistry, content: &str) -> String {
    let coord = registry.coord.lock().unwrap();
    coord.capture(
        &registry.default.handle,
        CaptureFrame::new(
            content, CaptureChannel::Typed, "wire-parity-tests",
            LatticeAnchor::udc("000"), "test", "test-model",
        ),
        1_700_000_000_000,
    ).expect("capture").id
}

/// Seed a drawer directly (bypassing moot_file_memory which requires subject)
/// so that the drawer has no stored subject — subject debt.
/// CaptureFrame::new() sets wing: None (defaults to "Agentic Memory"), so
/// we set frame.wing explicitly so the drawer lands in the named wing and is
/// visible to moot_lens_keystones queries scoped to that wing.
pub(super) fn seed_no_subject(registry: &EstateRegistry, content: &str, wing_name: &str) -> String {
    let coord = registry.coord.lock().unwrap();
    let mut frame = locus_kit::frames::CaptureFrame::new(
        content, locus_kit::drawer_operational::CaptureChannel::Typed, "r",
        locus_kit::estate_types::LatticeAnchor::udc("000"), "test", "test-model",
    );
    frame.wing = Some(wing_name.to_owned());
    coord.capture(
        &registry.default.handle,
        frame,
        1_700_000_000_000,
    ).expect("capture no-subject").id
}
