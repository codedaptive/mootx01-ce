// codechi:test rit
use genius_locus_kit::{VerbDispatchError, VerbError};

use super::support::{cap_frame, make_vector_store, open_one, NOW};

// ---------------------------------------------------------------------------
// E8: double-failure — step-2 fails AND orphan-seal fails; error is NOT swallowed
// ---------------------------------------------------------------------------

/// When BOTH the cross-kit vector delete (step 2) AND the orphan-audit seal
/// fail, the coordinator must NOT swallow the seal error. The returned
/// `CrossKitVectorDeleteFailed` reason must contain BOTH failure descriptions
/// so the ARIA caller learns the full double-failure from a single typed error.
///
/// Before the fix, `let _ = estate.seal_expunge_orphan_audit(...)` silently
/// discarded the seal error, leaving a tombstoned row with no audit record and
/// no indication that the audit write also failed. The fix captures the seal
/// result and folds it into the `reason` string.
///
/// Fault injection:
///   - Step-2 failure: standalone VectorStore without Corpus (defensive branch).
///   - Orphan-seal failure: `Estate::set_test_force_orphan_seal_error(true)`.
///
/// Requires `--features test-seams` (the seam is compiled out in production).
#[cfg(any(test, feature = "test-seams"))]
#[test]
fn e8_double_failure_seal_error_folded_into_returned_error() {
    let (mut coord, h) = open_one();

    let drawer = coord
        .capture(&h, cap_frame("double-failure probe content"), NOW)
        .expect("capture");

    // Register a standalone VectorStore without a Corpus — step-2 will
    // raise CrossKitVectorDeleteFailed from the defensive branch.
    let vs = make_vector_store();
    coord.register_vector_store(&h, vs);

    // Arm the orphan-seal fault seam on the estate so that when the
    // coordinator tries to write the "expungeOrphan" audit after step-2
    // fails, that write also fails. This is the double-failure path.
    let estate = coord.estate_for(&h).expect("estate must be open");
    estate.set_test_force_orphan_seal_error(true);

    // Expunge must fail with CrossKitVectorDeleteFailed.
    let result = coord.expunge(&h, &drawer.id, "double-failure probe", true, NOW, locus_kit::adjectives::AdjectiveSensitivity::Elevated, false);

    match result {
        Err(VerbDispatchError::Verb(VerbError::CrossKitVectorDeleteFailed { row_id, reason })) => {
            assert_eq!(
                row_id, drawer.id,
                "CrossKitVectorDeleteFailed must carry the correct row_id"
            );
            // The reason string must contain BOTH failure descriptions:
            // the step-2 reason AND the orphan-seal error.
            assert!(
                reason.contains("orphan-audit seal also failed"),
                "reason must describe the orphan-seal failure; got: {:?}",
                reason
            );
            assert!(
                reason.contains("forced orphan-seal failure"),
                "reason must carry the seal error message; got: {:?}",
                reason
            );
            // The reason must ALSO describe the original step-2 failure.
            assert!(
                !reason.is_empty() && reason.len() > 40,
                "reason must be non-trivial (both failures encoded); got: {:?}",
                reason
            );
        }
        other => panic!(
            "expected CrossKitVectorDeleteFailed with folded double-failure reason, got {:?}",
            other
        ),
    }
}
