// codechi:test rit
//! S3: on a locusOnly estate the sweep closes the audit gap with nothing to
//! re-delete.

use genius_locus_kit::EstateCoordinator;
use locus_kit::adjectives::AdjectiveSensitivity;

use super::support::{cap_frame, open_one, NOW, NOW2};

// ---------------------------------------------------------------------------
// Helper: tombstone a row WITHOUT sealing any audit event.
//
// This simulates the crash-window: step 1 (LocusKit tombstone+scrub) ran,
// but the process crashed before step 3 (audit seal). The row is tombstoned
// and content is zeroed; no "tombstone" or "expungeOrphan" audit exists.
// ---------------------------------------------------------------------------

fn seed_crash_window(
    coord: &EstateCoordinator,
    handle: &genius_locus_kit::handle::EstateHandle,
    content: &str,
) -> String {
    let drawer = coord
        .capture(handle, cap_frame(content), NOW)
        .expect("capture for crash-window seed");

    let estate = coord.estate_for(handle).expect("estate for crash-window seed");
    // `seal_audit: false` — tombstones and scrubs the row but holds the event
    // unsealed (the GLK coordinator path). We immediately discard the event
    // to simulate a crash before the seal call.
    let _unsealed = estate
        .expunge(&drawer.id, "crash-window-sim", true, NOW2, false, AdjectiveSensitivity::Secret, false)
        .expect("estate expunge (no seal) for crash-window seed");

    drawer.id
}

// ---------------------------------------------------------------------------
// S3: locusOnly crash-window — no Corpus or VectorStore registered
// ---------------------------------------------------------------------------

/// Seeds a crash-window tombstoned row on a locusOnly estate (no Corpus,
/// no VectorStore registered). The sweep finds the row, the re-delete step
/// is a no-op (nothing to delete from — no cross-kit stores registered),
/// and the row is sealed with a synthetic expungeOrphan audit.
///
/// The audit gap is closed (remediated_count == 1) even though no vector
/// embedding was ever written for this row. This mirrors the happy-path
/// locusOnly expunge: it succeeds without attempting a cross-kit delete.
#[test]
fn s3_sweep_locusonly_closes_audit_gap_with_no_vector_store() {
    let (coord, h) = open_one();

    // No Corpus or VectorStore registered — locusOnly estate.
    let row_id = seed_crash_window(&coord, &h, "s3 locus-only crash window");

    // Run sweep on locusOnly estate.
    let result = coord
        .run_expunge_integrity_sweep(&h, NOW2 + 1)
        .expect("sweep must not fail fatally");

    // No corpus/VectorStore → re-delete is a no-op → closure returns Ok(())
    // → remediated_count is incremented (the audit gap is closed).
    assert_eq!(
        result.remediated_count, 1,
        "locusOnly sweep must close the audit gap (remediated_count == 1); got {:?}",
        result
    );
    assert_eq!(
        result.orphaned_count, 0,
        "orphaned_count must be zero for locusOnly estate; got {:?}",
        result
    );
    assert!(
        result.per_row_errors.is_empty(),
        "no per-row errors expected for locusOnly sweep; got {:?}",
        result.per_row_errors
    );

    // Verify: audit trail now has an expungeOrphan event.
    let estate = coord.estate_for(&h).expect("estate after sweep");
    let trail = estate.audit_trail(&row_id).expect("audit_trail after sweep");
    let orphan_count = trail.iter().filter(|e| e.verb == "expungeOrphan").count();
    assert_eq!(
        orphan_count, 1,
        "exactly one expungeOrphan audit must exist after locusOnly sweep; trail verbs: {:?}",
        trail.iter().map(|e| &e.verb).collect::<Vec<_>>()
    );
}
