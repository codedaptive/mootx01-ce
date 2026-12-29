// codechi:test rit
//! Dreaming sink rows: diary and proposal rows carry the cycle instant in epoch
//! milliseconds.

use aria_mcp::dream_runner::run_one_dreaming_cycle_with_after_open;
use aria_mcp::estate_registry::{EstateRegistry, EstateOpening};

use super::support::{seed_dreaming_queue, temp_sqlite_path, SESSION_ID};

// ─────────────────────────────────────────────────────────────────────────────
// Test 6 — Sink rows carry the cycle instant in epoch milliseconds
// ─────────────────────────────────────────────────────────────────────────────

/// One `run_one_dreaming_cycle_with_after_open` run stamps every diary and proposal row its
/// dreaming sinks write with the cycle instant in epoch milliseconds (R-221
/// item 3, K-277). The runner converts its seconds parameter once, with
/// `epoch_millis_from_secs`, and gives each sink that value. A sink handed the
/// raw seconds stores a 1970 date. The rows are read back through a fresh
/// `EstateRegistry` and each `filed_at` is compared to the millisecond instant.
///
/// The instant has a sub-second part, 2026-03-14T15:09:26.535Z, the same
/// fixture as NeuronKit's sink unit test. On this fixture ALPHA is the only
/// cycle that writes a diary row: THETA returns before its write with fewer
/// than two used drawers in the window, and OMEGA returns before its write
/// with no dreamed tunnel. ALPHA emits no proposals, so the proposal loop
/// checks nothing here. This test does not reach the THETA or OMEGA sink sites.
///
/// Rust-only. Swift's dreaming sinks take a `Date` on each method and have no
/// constructor instant, so this test has no Swift twin.
#[test]
fn dream_runner_sink_rows_carry_the_cycle_instant_in_milliseconds() {
    if crate::reexec::run_in_child() {
        return;
    }

    const CYCLE_INSTANT_SECS: f64 = 1_773_500_966.535;
    let expected_ms = substrate_types::epoch_millis::epoch_millis_from_secs(CYCLE_INSTANT_SECS);
    assert_eq!(
        expected_ms, 1_773_500_966_535_i64,
        "pre-condition: the fixture instant is 2026-03-14T15:09:26.535Z in epoch milliseconds"
    );

    let (_scratch, path) = temp_sqlite_path("sink-millis");
    let registry = EstateRegistry::new_sqlite(&path, "dream-test-owner")
        .expect("new_sqlite must succeed on a fresh path");
    seed_dreaming_queue(&registry, expected_ms);
    drop(registry);

    let result = run_one_dreaming_cycle_with_after_open(
        &path,
        "dream-test-owner",
        EstateOpening::REGISTERED,
        persistence_kit::EstateEncryptionConfig::plaintext(),
        CYCLE_INSTANT_SECS,
        SESSION_ID,
        || Ok(()),
    )
    .expect("run_one_dreaming_cycle_with_after_open must not error on a seeded estate");
    assert!(
        result.cycle_ran,
        "setup: the seeded queue must run the cycle"
    );

    let reopened =
        EstateRegistry::new_sqlite_with(&path, "dream-test-owner", EstateOpening::REGISTERED, persistence_kit::EstateEncryptionConfig::plaintext())
            .expect("the estate must reopen after the run");
    let coord = reopened.coord.lock().expect("coordinator lock");
    let handle = &reopened.default.handle;

    let diary = coord
        .diary_entries(handle, "dreaming-daemon", 100)
        .expect("diary_entries read");
    assert!(
        !diary.is_empty(),
        "the cycle must write at least one dreaming-daemon diary entry"
    );
    for entry in &diary {
        assert_eq!(
            entry.filed_at, expected_ms,
            "diary row must carry the cycle instant in epoch milliseconds, not seconds"
        );
    }

    let proposals = coord
        .recall_proposals(handle)
        .expect("recall_proposals read");
    for proposal in &proposals {
        assert_eq!(
            proposal.filed_at, expected_ms,
            "proposal row must carry the cycle instant in epoch milliseconds, not seconds"
        );
    }
}
