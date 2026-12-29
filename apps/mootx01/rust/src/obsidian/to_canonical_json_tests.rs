// codechi:test zit
use super::to_canonical_json;
use crate::obsidian::obsidian_test_support::assert_vector_parity;
use crate::obsidian::ObsidianStatus;

/// Full state-machine lifecycle vector.
/// Covers: blocked(no-auth) → paused → starting → scanning →
///         synchronizing → idle → waiting → paused(disabled).
#[test]
fn c6_p1_lifecycle_parity() {
    assert_vector_parity("status-lifecycle.json");
}

/// Error and interruption scenarios.
/// Covers: interrupted(retryable) with/without checkpoint,
///         failed(non-retryable), blocked(daemon-blocked),
///         interrupted mid-batch with pendingCount/totalCount.
#[test]
fn c6_p2_error_states_parity() {
    assert_vector_parity("status-error-states.json");
}

/// Checkpoint field invariant vectors.
/// Covers: paused with no checkpoint, idle with 0/1/large recordCount,
///         waiting with checkpoint, interrupted with checkpoint.
#[test]
fn c6_p3_checkpoint_parity() {
    assert_vector_parity("status-checkpoint.json");
}

/// Synchronizing state vectors with various pendingCount/totalCount.
/// Covers: all-pending, half done, one remaining, zero pending (= about to
///         become idle), synchronizing with prior-run checkpoint.
#[test]
fn c6_p4_synchronizing_parity() {
    assert_vector_parity("status-synchronizing.json");
}

/// checkpointAt/recordCount invariant — mismatched pair omits both.
///
/// If a caller provides checkpointAt without recordCount (or vice versa),
/// to_canonical_json omits BOTH fields rather than violating the invariant.
#[test]
fn c6_u15_mismatched_checkpoint_omits_both() {
    // Construct directly (bypassing parse_status which also enforces it).
    let status = ObsidianStatus::Idle {
        checkpoint_at: Some("2026-08-23T14:00:00Z".to_string()),
        record_count: None,   // ← mismatched: checkpointAt present, recordCount absent
    };
    let json = to_canonical_json(&status);
    assert!(json.get("checkpointAt").is_none(), "checkpointAt must be absent when recordCount is absent");
    assert!(json.get("recordCount").is_none(), "recordCount must be absent when checkpointAt is absent");
}
