//! Shared setup for the reclassify_fdc tests: the live-dispatcher call
//! helpers and the stale-drawer seed.

use aria_mcp::{dispatcher::Dispatcher, estate_registry::EstateRegistry};
use serving_lib::JSONRPCRequest;
use locus_kit::{
    drawer_operational::CaptureChannel,
    estate_types::LatticeAnchor,
    frames::CaptureFrame,
};

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// Drive a tool through the live Dispatcher (v2 route).
pub(super) fn call(dispatcher: &Dispatcher, tool: &str, arguments: serde_json::Value) -> serde_json::Value {
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(serde_json::json!({
        "jsonrpc":"2.0", "id":1, "method":"tools/call",
        "params":{"name":tool,"arguments":arguments}
    })).unwrap()).unwrap();
    serde_json::from_slice::<serde_json::Value>(&dispatcher.handle(&request).encoded()).unwrap()
}

/// Extract `structuredContent.data` from a tool result.
pub(super) fn data(result: &serde_json::Value) -> &serde_json::Value {
    &result["result"]["structuredContent"]["data"]
}

pub(super) fn is_success(result: &serde_json::Value) -> bool {
    result["result"]["isError"] == serde_json::json!(false)
}

/// Seed one drawer with stale UDC code "362.4" using git-command content.
/// The FDC classifier reclassifies git content to the "000" sentinel, so this
/// drawer is a suspect candidate for reclassify_fdc. Returns the drawer id.
pub(super) fn seed_stale_drawer(registry: &EstateRegistry) -> String {
    let frame = CaptureFrame::new(
        "git update-index --refresh && rm .git/index.lock",
        CaptureChannel::Typed,
        "test-room",
        // Stale code "362.4" — FDC will reclassify git content to "000".
        LatticeAnchor::new("362.4", None, Some("Q12131".to_owned()), None),
        "fdc-reclassify-tests",
        "minilm-v6",
    );
    let handle = registry.default.handle.clone();
    let drawer = registry.default.coord.lock().unwrap()
        .capture(&handle, frame, 1_700_000_000_000)
        .expect("capture must succeed");
    drawer.id.clone()
}
