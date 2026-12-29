// codechi:test rit
//! `run_one_dreaming_cycle_with_after_open` cycle gate: a seeded queue runs the cycle;
//! an empty queue and a nonexistent estate path run none.

use aria_mcp::dream_runner::run_one_dreaming_cycle_with_after_open;
use aria_mcp::estate_registry::{EstateRegistry, EstateOpening};
use std::path::Path;

use crate::scratch::ScratchDir;

use super::support::{seed_dreaming_queue, temp_sqlite_path, NOW, NOW_MILLIS, SESSION_ID};

// ─────────────────────────────────────────────────────────────────────────────
// Test 1 — Non-empty queue → REM-ALPHA runs
// ─────────────────────────────────────────────────────────────────────────────

/// Seeding the dreaming queue with ≥1 pending item then calling
/// `run_one_dreaming_cycle_with_after_open` must return `cycle_ran = true`.
/// After the cycle the queue must be drained (pending count = 0 or None for
/// the next probe, since the cycle drains all items).
///
/// This is the primary positive test: the cycle fires when there is work.
#[test]
fn dream_runner_nonempty_queue_cycle_ran() {
    if crate::reexec::run_in_child() {
        return;
    }

    let (_scratch, path) = temp_sqlite_path("nonempty");

    // Build a real SQLite estate and seed the dreaming queue.
    let registry = EstateRegistry::new_sqlite(&path, "dream-test-owner")
        .expect("new_sqlite must succeed on a fresh path");
    seed_dreaming_queue(&registry, NOW_MILLIS);

    // Verify the queue is non-empty before the cycle — the seed worked.
    {
        let coord = registry.coord.lock().unwrap();
        coord.mount_dreaming_queue(&registry.default.handle);
        let before = coord.dreaming_queue_pending_count_for_gate(&registry.default.handle);
        assert!(
            matches!(before, Some(n) if n > 0),
            "dreaming queue must have pending items before cycle; got {before:?}"
        );
    }
    // Drop the registry lock before calling run_one_dreaming_cycle_with_after_open, which opens
    // a fresh EstateRegistry internally (it needs to take the coordinator lock itself).
    drop(registry);

    // Run one REM-ALPHA cycle against the on-disk estate.
    let result = run_one_dreaming_cycle_with_after_open(
        &path, "dream-test-owner", EstateOpening::REGISTERED, persistence_kit::EstateEncryptionConfig::plaintext(),
        NOW, SESSION_ID, || Ok(()),
    )
    .expect("run_one_dreaming_cycle_with_after_open must not error on a seeded estate");

    assert!(
        result.cycle_ran,
        "cycle must run when the dreaming queue is non-empty; got cycle_ran=false"
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// Test 2 — Empty queue → gate fires, cycle skipped
// ─────────────────────────────────────────────────────────────────────────────

/// A fresh SQLite estate with no captures and no external-origin recalls has an
/// unmounted dreaming queue. `run_one_dreaming_cycle_with_after_open` must return
/// `cycle_ran = false` — the §12.2 pending-count gate correctly skips the cycle.
///
/// This is the anti-waste negative: an idle estate costs nothing per dreaming tick.
#[test]
fn dream_runner_empty_queue_no_cycle() {
    if crate::reexec::run_in_child() {
        return;
    }

    let (_scratch, path) = temp_sqlite_path("empty");

    // Create a bare estate with no dreaming items.
    let _registry = EstateRegistry::new_sqlite(&path, "dream-test-owner")
        .expect("new_sqlite must succeed on a fresh path");
    drop(_registry); // release before calling run_one_dreaming_cycle_with_after_open

    let result = run_one_dreaming_cycle_with_after_open(
        &path, "dream-test-owner", EstateOpening::REGISTERED, persistence_kit::EstateEncryptionConfig::plaintext(),
        NOW, SESSION_ID, || Ok(()),
    )
    .expect("run_one_dreaming_cycle_with_after_open must not error on an empty estate");

    assert!(
        !result.cycle_ran,
        "cycle must NOT run when the dreaming queue is empty; got cycle_ran=true"
    );
    assert_eq!(
        result.proposals_emitted, 0,
        "no proposals expected when cycle did not run"
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// Test 3 — Nonexistent estate path → no-op, no panic
// ─────────────────────────────────────────────────────────────────────────────

/// When `estate_path` does not exist on disk, `run_one_dreaming_cycle_with_after_open` must
/// return `cycle_ran = false` rather than panicking or returning an error.
/// This is the path-not-found guard in `dream_runner.rs`.
#[test]
fn dream_runner_nonexistent_path_noop() {
    // A path that does not exist. Its parent is absent too, and both sit under a
    // scratch directory so nothing is left behind in the temp directory.
    let scratch = ScratchDir::new("aria_mcp_dream_absent");
    let absent = scratch.join("absent").join("estate.sqlite").to_string_lossy().into_owned();
    assert!(
        !Path::new(&absent).exists(),
        "pre-condition: path must not exist for this test to be meaningful"
    );

    let result = run_one_dreaming_cycle_with_after_open(
        &absent, "dream-test-owner", EstateOpening::REGISTERED, persistence_kit::EstateEncryptionConfig::plaintext(),
        NOW, SESSION_ID, || Ok(()),
    )
    .expect("run_one_dreaming_cycle_with_after_open must not error for a nonexistent path");

    assert!(
        !result.cycle_ran,
        "cycle must not run against a nonexistent estate path"
    );
}
