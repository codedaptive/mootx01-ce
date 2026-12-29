//! Shared setup for the memory adapter tests: reply readers, the direct
//! adapter seam and its seeding helpers, the size-cap constants, and the
//! selected-v2 session helpers the port-parity pieces share.

use std::collections::BTreeMap;
use crate::test_support;
use test_support::SelectedV2Session;
use aria_mcp::{
    estate_registry::EstateRegistry,
    memory_adapter::dispatch_memory,
};
use serving_lib::{JSONRPCError, JSONRPCErrorCode, JsonValue};
use locus_kit::{
    adjectives::AdjectiveSensitivity,
    drawer::Drawer,
    drawer_operational::CaptureChannel,
    estate_types::LatticeAnchor,
    frames::CaptureFrame,
};

pub(super) fn text(result: &serde_json::Value) -> &str {
    result["content"][0]["text"].as_str().unwrap_or("")
}

pub(super) fn is_error(result: &serde_json::Value) -> bool {
    result["isError"] == serde_json::json!(true)
}

/// Assert `result` is a runner refusal: `isError` true and exactly `expected`.
pub(super) fn expect_refusal(result: &serde_json::Value, expected: &str) {
    assert_eq!(result["isError"], serde_json::json!(true), "a refusal must be isError:true; got: {result:?}");
    assert_eq!(text(result), expected, "refusal text");
}

/// Construct the production adapter's direct live seam with an explicit enabled
/// flag. Adapter behavior does not need a process-global environment mutation.
pub(super) fn with_memory_enabled<F>(f: F)
where
    F: FnOnce(&EstateRegistry),
{
    let registry = EstateRegistry::new_inmemory_bare();
    f(&registry);
}

/// Seed a drawer directly into the `memories` wing at the given room path
/// (the room is the tail after "/memories/", e.g. "foo.txt").
pub(super) fn seed_memory_file(
    registry: &EstateRegistry,
    room: &str,
    content: &str,
    sensitivity: AdjectiveSensitivity,
) {
    let mut frame = CaptureFrame::new(
        content,
        CaptureChannel::Actuator,
        room,
        LatticeAnchor::udc("000"),
        "aria-mcp-tests",
        "default",
    );
    frame.wing = Some("memories".to_string());
    frame.sensitivity = sensitivity;
    let coord = registry.coord.lock().unwrap();
    coord
        .capture(&registry.default.handle, frame, NOW_MS)
        .expect("seed_memory_file: capture must succeed");
}

pub(super) const NOW_MS: i64 = 1_790_000_000_000;

pub(super) fn call(
    name: &str,
    a: &BTreeMap<String, JsonValue>,
    registry: &EstateRegistry,
) -> serde_json::Value {
    assert_eq!(name, "memory", "this helper exercises only the memory adapter seam");
    dispatch_memory(a, registry, true, NOW_MS).expect("memory adapter must not throw")
}

/// The content ceiling in UTF-8 bytes shared by create, str_replace and insert.
pub(super) const CAP: usize = 102_400;
/// The refusal for resulting content over the ceiling.
pub(super) const CAP_REFUSAL: &str = "Error: File content exceeds maximum size of 102400 bytes";

/// Ids of every drawer the estate holds, live or withdrawn.
pub(super) fn drawer_ids(registry: &EstateRegistry) -> std::collections::BTreeSet<String> {
    let coord = registry.coord.lock().unwrap();
    coord
        .all_drawers(&registry.default.handle)
        .expect("all_drawers must succeed")
        .into_iter()
        .map(|d| d.id)
        .collect()
}

pub(super) fn create_file(registry: &EstateRegistry, path: &str, body: &str) {
    let r = call("memory", &args! {"command" => "create", "path" => path, "file_text" => body}, registry);
    assert_eq!(text(&r), format!("File created successfully at: {path}"), "create {path}");
    assert!(!is_error(&r));
}

pub(super) fn view_text(registry: &EstateRegistry, path: &str) -> String {
    text(&call("memory", &args! {"command" => "view", "path" => path}, registry)).to_string()
}

// ---------------------------------------------------------------------------
// Port parity. The parity pieces drive the memory tool through the
// selected-v2 dispatcher (`tools/call`): a refusal arrives as the JSON-RPC
// error the wire carries, with its `data`; a storage failure arrives as an
// `isError` result. Stored state is read through the coordinator's public API.
// ---------------------------------------------------------------------------

/// A session whose default estate is a fresh in-memory estate, memory tool on.
pub(super) fn session_with_memory() -> SelectedV2Session {
    SelectedV2Session::new_with_memory_enabled(EstateRegistry::new_inmemory_bare())
}

/// One memory call through `tools/call`.
pub(super) fn memory_call(
    session: &SelectedV2Session,
    a: &BTreeMap<String, JsonValue>,
) -> Result<serde_json::Value, JSONRPCError> {
    session.call("memory", a)
}

/// A memory call that must reply (not answer with a JSON-RPC error) and must
/// not be `isError`.
pub(super) fn expect_ok(outcome: Result<serde_json::Value, JSONRPCError>, what: &str) -> serde_json::Value {
    let reply = outcome.unwrap_or_else(|e| panic!("{what} must not be a JSON-RPC error: {e:?}"));
    assert!(!is_error(&reply), "{what} must succeed; got {reply}");
    reply
}

/// A create through `tools/call` that must succeed.
pub(super) fn create_through_call(session: &SelectedV2Session, path: &str, body: &str) {
    let outcome = memory_call(session, &args! {"command" => "create", "path" => path, "file_text" => body});
    let reply = expect_ok(outcome, &format!("create {path}"));
    assert_eq!(text(&reply), format!("File created successfully at: {path}"));
}

/// The -32602 error object of the shared decoder shape: code -32602, the
/// message, and `data` with `code` "invalid_argument", `path` "$.<key>", the
/// message, and a `correction` only when one is given.
pub(super) fn invalid_argument_error(key: &str, message: &str, correction: Option<&str>) -> JSONRPCError {
    let mut data = serde_json::json!({
        "code": "invalid_argument",
        "path": format!("$.{key}"),
        "message": message,
    });
    if let Some(correction) = correction {
        data["correction"] = serde_json::json!(correction);
    }
    JSONRPCError {
        code: JSONRPCErrorCode::INVALID_PARAMS,
        message: message.to_string(),
        data: Some(data),
    }
}

/// The outcome must be exactly this JSON-RPC error object: code, message and
/// data all equal.
pub(super) fn assert_refused_with(outcome: Result<serde_json::Value, JSONRPCError>, expected: JSONRPCError) {
    match outcome {
        Err(error) => assert_eq!(error, expected, "the JSON-RPC error object"),
        Ok(reply) => panic!("expected the JSON-RPC error {expected:?}; got a reply {reply}"),
    }
}

/// The live drawer the memory tool keeps at `path` (a `/memories/<room>` path),
/// read through the coordinator's public drawer API. Withdraw moves the state
/// axis and leaves `tombstoned_at` unset, so a superseded or withdrawn copy is
/// not live by its state accessors (the rule `drawers_holding` in
/// `search_after_drain.rs` applies).
pub(super) fn live_drawer_at(session: &SelectedV2Session, path: &str) -> Option<Drawer> {
    let room = path.strip_prefix("/memories/")?.to_string();
    let coord = session.coord.lock().unwrap();
    let handle = &session.default.handle;
    let all = coord.all_drawers(handle).expect("all_drawers must succeed");
    let node_ids: Vec<String> = all.iter().map(|d| d.parent_node_id.clone()).collect();
    let names = coord.try_resolve_drawer_node_names(handle, &node_ids).expect("resolve node names");
    all.into_iter().find(|d| {
        d.tombstoned_at.is_none()
            && !d.is_knew_past()
            && !d.is_terminal()
            && names
                .get(&d.parent_node_id)
                .map_or(false, |(w, r)| w == "memories" && *r == room)
    })
}

/// The stored content of the live drawer at `path`.
pub(super) fn stored_content(session: &SelectedV2Session, path: &str) -> String {
    live_drawer_at(session, path)
        .unwrap_or_else(|| panic!("no live drawer at {path}"))
        .content
}
