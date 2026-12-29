// codechi:test rit
//! A lifecycle-gate refusal on the v2 memory-mutation surface is `gate_refused`
//! with the actionable phrase from the shared gate table; any other lower
//! failure stays `mutation_unavailable`.

use std::collections::BTreeMap;
use crate::test_support;
use test_support::SelectedV2Session;

use aria_mcp::estate_registry::EstateRegistry;
use serving_lib::JsonValue;
use crate::scratch::ScratchDir;

macro_rules! args {
    ( $( $k:expr => $v:expr ),+ $(,)? ) => {{
        let mut m = BTreeMap::new();
        $( m.insert($k.to_string(), JsonValue::try_from(serde_json::json!($v)).unwrap()); )+
        m
    }};
}

/// Capture an active drawer through the direct GLK seam. Returns its id.
fn capture_active(session: &SelectedV2Session, content: &str) -> String {
    use locus_kit::default_wings::DEFAULT_WING_NAME;
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::CaptureFrame;
    let mut frame = CaptureFrame::new(content, CaptureChannel::Actuator, "gate-refusal-tests",
        LatticeAnchor::udc("000"), "gate-refusal-tests", "default");
    frame.wing = Some(DEFAULT_WING_NAME.to_string());
    let coord = session.coord.lock().unwrap();
    coord.capture(&session.default.handle, frame, aria_mcp::dispatch::wall_now())
        .expect("direct capture must succeed").id
}

fn refusal(result: &serde_json::Value) -> (String, String) {
    assert_eq!(result["isError"], serde_json::json!(true), "expected a refusal, got: {result}");
    let error = &result["structuredContent"]["error"];
    (error["code"].as_str().unwrap_or_default().to_owned(), error["message"].as_str().unwrap_or_default().to_owned())
}

#[test]
fn rejecting_an_active_memory_is_a_gate_refusal_with_the_shared_phrase() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let id = capture_active(&session, "an active memory the gate will not reject");
    let result = session.call("moot_update_memory", &args!["memory_id" => id.as_str(), "mutation" => "reject"])
        .expect("a gate refusal is a tool result, not a JSON-RPC error");
    let result = serde_json::to_value(&result).unwrap();
    assert_eq!(refusal(&result), ("gate_refused".to_owned(),
        "reject failed: cannot reject an active memory; contest or withdraw it first".to_owned()));
}

#[test]
fn a_failure_that_is_not_a_gate_refusal_stays_mutation_unavailable() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let id = capture_active(&session, "an active memory with nothing to resolve");
    // `resolve` from active fails its source-state guard, not the lifecycle automaton, so the
    // reason carries no gate sentinel and nothing is named to the caller.
    let result = session.call("moot_update_memory", &args!["memory_id" => id.as_str(), "mutation" => "resolve"])
        .expect("an unavailable mutation is a tool result, not a JSON-RPC error");
    let result = serde_json::to_value(&result).unwrap();
    assert_eq!(refusal(&result), ("mutation_unavailable".to_owned(),
        "The requested mutation is unavailable in the selected estate.".to_owned()));
}

#[test]
fn contest_then_resolve_still_succeeds() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let id = capture_active(&session, "a memory contested and then resolved");
    for mutation in ["contest", "resolve"] {
        let result = session.call("moot_update_memory", &args!["memory_id" => id.as_str(), "mutation" => mutation])
            .expect("tool result");
        let result = serde_json::to_value(&result).unwrap();
        assert_eq!(result["isError"], serde_json::json!(false), "{mutation}: {result}");
    }
}

#[test]
fn rejecting_a_rejected_memory_is_a_gate_refusal() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let id = capture_active(&session, "a memory contested, rejected, then rejected again");
    for mutation in ["contest", "reject"] {
        let result = session.call("moot_update_memory", &args!["memory_id" => id.as_str(), "mutation" => mutation])
            .expect("tool result");
        assert_eq!(result["isError"], serde_json::json!(false), "{mutation}: {result}");
    }
    let result = session.call("moot_update_memory", &args!["memory_id" => id.as_str(), "mutation" => "reject"])
        .expect("tool result");
    let (code, message) = refusal(&result);
    assert_eq!(code, "gate_refused");
    assert!(message.contains("already rejected"), "got: {message}");
}

/// Asserts a wire refusal is `gate_refused` with exactly `message`, and not retryable.
fn assert_gate_refused(result: &serde_json::Value, message: &str) {
    let (code, text) = refusal(result);
    assert_eq!(code, "gate_refused", "{result}");
    assert_eq!(text, message, "{result}");
    assert_eq!(result["structuredContent"]["error"]["retryable"], serde_json::json!(false), "{result}");
}

/// A correction on a withdrawn memory is refused by LocusKit's correction path (the S-40
/// refusal, `from == to` on the withdrawn raw) and answers `gate_refused` with the withdrawn
/// phrase, not `mutation_unavailable`.
#[test]
fn correction_on_withdrawn_memory_is_gate_refused() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let id = capture_active(&session, "a memory withdrawn and then corrected");
    let withdraw = session.call("moot_withdraw_memory", &args!["memory_id" => id.as_str(), "reason" => "obsolete"])
        .expect("a withdraw is a tool result, not a JSON-RPC error");
    assert_eq!(withdraw["isError"], serde_json::json!(false), "the withdraw must succeed first: {withdraw}");
    // `elevated` is the caller's ceiling and differs from the held `normal`.
    let result = session.call("moot_update_memory", &args!["memory_id" => id.as_str(), "mutation" => "correct_sensitivity", "sensitivity" => "elevated"])
        .expect("a gate refusal is a tool result, not a JSON-RPC error");
    assert_gate_refused(&result, "correct_sensitivity failed: the memory's current state (withdrawn) does not allow this mutation; check it with moot_memory_search");
}

/// A transient SQLite session keeps the raw-state edit file-backed without federation identity setup.
fn file_backed_session(scratch: &ScratchDir) -> SelectedV2Session {
    let path = scratch.join("estate.sqlite").to_string_lossy().into_owned();
    let registry = EstateRegistry::new_sqlite_with(&path, "gate-refusal-tests", aria_mcp::estate_registry::EstateOpening::TRANSIENT, persistence_kit::EstateEncryptionConfig::plaintext())
        .expect("open the file-backed estate");
    SelectedV2Session::new(registry)
}

/// A correction on a pending memory is refused the same way. No verb files a pending drawer,
/// so the setup writes the raw state directly: the low six bits of `adjectiveBitmap` hold the
/// belief state (1 = pending). `g_state_cluster` is generated from that column, so the gate
/// sees the new state without a second write. The write does not refresh the row's
/// fingerprint (`adjectiveBitmap` is a fingerprint input, schema.rs:413); this setup relies on
/// the correction path not reading the fingerprint.
#[test]
fn correction_on_pending_memory_is_gate_refused() {
    let scratch = ScratchDir::new("gate_refusal_pending");
    let session = file_backed_session(&scratch);
    let id = capture_active(&session, "a memory moved to pending and then corrected");
    {
        let conn = persistence_kit::sqlite_open_v2(scratch.join("estate.sqlite"), rusqlite::OpenFlags::default())
            .expect("SQLite initialization refused for the estate file")
            .expect("open the estate file");
        let changed = conn.execute(
            "UPDATE drawers SET adjectiveBitmap = (adjectiveBitmap & ~63) | 1 WHERE id = ?1",
            rusqlite::params![id],
        )
        .expect("set the captured drawer to pending");
        assert_eq!(changed, 1, "the setup must reach exactly the captured drawer");
    }
    // `public` differs from the held `private`.
    let result = session.call("moot_update_memory", &args!["memory_id" => id.as_str(), "mutation" => "correct_exportability", "exportability" => "public"])
        .expect("a gate refusal is a tool result, not a JSON-RPC error");
    assert_gate_refused(&result, "correct_exportability failed: the memory's current state (pending) does not allow this mutation; check it with moot_memory_search");
}
