//! Helpers for the moot_lens_partial_cue pieces: registry, dispatcher, request and seeders.

use aria_mcp::estate_posture::EstatePosture;
use aria_mcp::{
    dispatcher::Dispatcher,
    estate_registry::{EstateOpening, EstateRegistry},
};
use serving_lib::JSONRPCRequest;

/// Build a transient (no charter drawers) in-memory registry for partial-cue
/// mode tests.  Charter drawers seeded by `new_inmemory()` carry predictable
/// IDs (`00000000-0000-0000-0000-000000000001` etc.) and normal provenance
/// sensitivity, so they compete with the test memories and can rank first,
/// breaking the ranking assertions.  A TRANSIENT estate starts empty and only
/// contains what the test seeds, giving deterministic results.
pub(super) fn new_cue_registry() -> EstateRegistry {
    EstateRegistry::new_inmemory_with(EstateOpening::TRANSIENT)
}

/// Build a single-estate v2 Dispatcher from a registry, using the same pattern
/// as `make_dispatcher` in aria_v2_lens_dispatch_coverage_tests/support.rs.  The registry is consumed.
pub(super) fn make_cue_dispatcher(registry: EstateRegistry) -> Dispatcher {
    Dispatcher::new(registry, "aria-mcp-test", "test", "test-serial", None)
        .with_posture(EstatePosture::Live)
}

/// Wrap arguments into a well-formed tools/call JSON-RPC 2.0 request for the
/// v2 surface path.
pub(super) fn cue_tools_call(name: &str, arguments: serde_json::Value) -> JSONRPCRequest {
    JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(serde_json::json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": { "name": name, "arguments": arguments }
    })).unwrap())
    .expect("tools/call request must decode")
}

/// Dispatch through Dispatcher::handle, assert no protocol-level error, and
/// return the result value for inspection.  Protocol errors mean the tool was
/// not found or a framing error occurred — either is a hard test failure.
pub(super) fn cue_dispatch_unwrap(dispatcher: &Dispatcher, request: JSONRPCRequest) -> serde_json::Value {
    let response = serde_json::from_slice::<serde_json::Value>(&dispatcher.handle(&request).encoded())
        .expect("JSONRPCResponse must serialize");
    assert!(
        response.get("error").is_none(),
        "expected a result response, not a JSON-RPC protocol error; full response: {response:?}"
    );
    response["result"].clone()
}

/// Seed a memory with a specific UDC lattice anchor and provenance sensitivity
/// directly into the default estate. Used by partial-cue mode tests to set up
/// controlled FingerprintBlock content:
/// - block0 (structure) is driven by provenance sensitivity bitmap bits
/// - block1 (concept)   is driven by the UDC lattice anchor
/// - block2 (temporal)  is driven by random lineageHash + captureWeekBucket
pub(super) fn seed_cue_memory(
    registry: &EstateRegistry,
    content: &str,
    udc_code: &str,
    sensitivity: locus_kit::provenance::Sensitivity,
) -> String {
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::CaptureFrame;

    let mut frame = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "cue-mode-test",
        LatticeAnchor::udc(udc_code),
        "aria-mcp-tests",
        "default",
    );
    frame.provenance_sensitivity = sensitivity;
    let now = aria_mcp::dispatch::wall_now();
    let coord = registry.coord.lock().unwrap();
    coord
        .capture(&registry.default.handle, frame, now)
        .expect("seed_cue_memory capture must succeed")
        .id
}

/// Seed a partial-cue memory with an explicit subject AND content (both non-empty,
/// deliberately different so the omit-if-equal bestSpan branch does not fire).
pub(super) fn seed_cue_memory_with_subject(
    registry: &EstateRegistry,
    subject: &str,
    content: &str,
    udc_code: &str,
    sensitivity: locus_kit::provenance::Sensitivity,
) -> String {
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::CaptureFrame;

    let mut frame = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "cue-mode-test",
        LatticeAnchor::udc(udc_code),
        "aria-mcp-tests",
        "default",
    );
    frame.subject = Some(subject.to_owned());
    frame.provenance_sensitivity = sensitivity;
    let now = aria_mcp::dispatch::wall_now();
    let coord = registry.coord.lock().unwrap();
    coord
        .capture(&registry.default.handle, frame, now)
        .expect("seed_cue_memory_with_subject capture must succeed")
        .id
}
