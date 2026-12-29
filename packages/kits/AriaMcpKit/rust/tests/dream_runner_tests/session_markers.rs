// codechi:test zit
//! Dream bracket markers: `dreamStart` and `dreamEnd` both carry the session id
//! the caller passed.

use aria_mcp::dream_runner::run_one_dreaming_cycle_with_after_open;
use aria_mcp::estate_registry::{EstateRegistry, EstateOpening};

use super::support::{seed_dreaming_queue, temp_sqlite_path, NOW, NOW_MILLIS, SESSION_ID};

// ─────────────────────────────────────────────────────────────────────────────
// Test 5 — Bracket markers carry the caller's session id
// ─────────────────────────────────────────────────────────────────────────────

/// One `run_one_dreaming_cycle_with_after_open` run on a seeded estate writes exactly one
/// `dreamStart` and one `dreamEnd` marker, and both carry the reason
/// `session=<SESSION_ID>`, the id the caller passed. The runner threads the
/// caller's id to `run_cycle` and mints none of its own, so a runner that
/// passes any other id fails the exact-reason assertion. The markers are read
/// back through a fresh `EstateRegistry` opened the way the runner opens it, so
/// the test depends on no crate-private function. Twin of Swift
/// `cycleStampsCallerSessionIDOnBothMarkers` in
/// `apps/mootx01/Tests/Mootx01CLITests/DreamSessionIDTests.swift`.
#[test]
fn cycle_stamps_caller_session_id_on_both_markers() {
    if crate::reexec::run_in_child() {
        return;
    }

    let (_scratch, path) = temp_sqlite_path("session-id");
    let registry = EstateRegistry::new_sqlite(&path, "dream-test-owner")
        .expect("new_sqlite must succeed on a fresh path");
    seed_dreaming_queue(&registry, NOW_MILLIS);
    drop(registry);

    let result = run_one_dreaming_cycle_with_after_open(
        &path, "dream-test-owner", EstateOpening::REGISTERED, persistence_kit::EstateEncryptionConfig::plaintext(),
        NOW, SESSION_ID, || Ok(()),
    )
    .expect("run_one_dreaming_cycle_with_after_open must not error on a seeded estate");
    assert!(
        result.cycle_ran,
        "setup: the seeded queue must run the cycle"
    );

    let reopened =
        EstateRegistry::new_sqlite_with(&path, "dream-test-owner", EstateOpening::REGISTERED, persistence_kit::EstateEncryptionConfig::plaintext())
            .expect("the estate must reopen after the run");
    let markers: Vec<(String, String)> = {
        let coord = reopened.coord.lock().expect("coordinator lock");
        let events = coord
            .audit_events(&reopened.default.handle, None, 1_000)
            .expect("audit_events read");
        events
            .iter()
            .filter(|e| matches!(e.verb.as_str(), "dreamStart" | "dreamEnd"))
            .map(|e| (e.verb.clone(), e.reason.clone().unwrap_or_default()))
            .collect()
    };

    assert_eq!(
        markers.len(),
        2,
        "one ALPHA run writes one dreamStart and one dreamEnd: {markers:?}"
    );
    assert_eq!(markers[0].0, "dreamStart", "the start bracket comes first");
    assert_eq!(markers[1].0, "dreamEnd", "the end bracket comes second");
    let expected = format!("session={SESSION_ID}");
    assert_eq!(
        markers[0].1, expected,
        "the start bracket must carry the caller's session id"
    );
    assert_eq!(
        markers[1].1, expected,
        "the end bracket must carry the caller's session id"
    );
}
