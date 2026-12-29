// codechi:test rit
//! S4: the sweep's re-delete scrubs an orphaned distillation-features-v1
//! lane entry.

use std::sync::Arc;

use crate::attached_corpus::register_attached;
use locus_kit::adjectives::AdjectiveSensitivity;

use super::support::{cap_frame, make_corpus, make_vector_store, open_one, NOW, NOW2};

// ---------------------------------------------------------------------------
// S4: sweep re-delete scrubs orphaned distillation-features-v1 lane entry
// ---------------------------------------------------------------------------

/// Three-sentence content is fingerprinted (writes a distillation-features-v1
/// lane entry in the VectorStore), then the process crashes between step 1
/// (LocusKit tombstone) and step 2 (cross-kit delete). The lane entry
/// survives the crash window. The integrity sweep's re-delete must now
/// scrub the distillation lane in addition to the corpus-model lane.
///
/// Parity: Swift `sweepRemediatesOrphanedDistillationLaneEntry`.
#[test]
fn s4_sweep_remediates_orphaned_distillation_lane_entry() {
    let (mut coord, h) = open_one();

    // Three-sentence content with repeated named entity ("Rhenium") so the
    // matrix path (≥3 sentences) produces a non-zero structural fingerprint —
    // which makes write_structural_fingerprint write a
    // distillation-features-v1 lane entry in the VectorStore. Same content
    // style as E10 (known to produce non-zero fingerprints via the default
    // extractor).
    let content = "Batch S4 used Rhenium wire. Tests on Rhenium passed. Labs shipped Rhenium early.";
    let drawer = coord
        .capture(&h, cap_frame(content), NOW)
        .expect("capture");

    // Register Corpus + VectorStore so the sweep's delete closure can
    // complete without hitting the standalone-VectorStore branch.
    // Indexing the drawer in the corpus is not required: remove_content is a
    // no-op for unindexed ids, matching the pattern used in E10.
    let corpus = make_corpus(&coord, &h);
    let vs = make_vector_store();
    let vs_ref = Arc::clone(&vs);
    register_attached(&mut coord, &h, corpus);
    coord.register_vector_store(&h, vs);

    // Write the lane entry — present when the structural fingerprint is
    // non-zero.
    let written = coord
        .write_structural_fingerprint(&h, &drawer.id, content, NOW + 100)
        .expect("write_structural_fingerprint");
    assert!(written, "write_structural_fingerprint must write a lane entry for the fixture");

    // Confirm the lane entry exists before the crash window.
    // Use vectors_for_item (the item's serving-generation rows, by item id)
    // rather than find_nearest so the check needs no probe fingerprint.
    let distill_lane = genius_locus_kit::brain::fingerprint_lane::DISTILLATION_LANE_MODEL_ID;
    let before_vecs = vs_ref
        .vectors_for_item(&drawer.id)
        .expect("vectors_for_item before crash-window");
    let has_distill_before = before_vecs.iter().any(|v| v.model_id == distill_lane);
    assert!(
        has_distill_before,
        "distillation lane entry must exist after the fingerprint write; got model_ids {:?}",
        before_vecs.iter().map(|v| &v.model_id).collect::<Vec<_>>()
    );

    // Crash-window: tombstone the row WITHOUT sealing any audit event.
    // `seal_audit: false` means step 1 (LocusKit storage expunge) ran but
    // step 2 (cross-kit delete) and step 3 (audit seal) never executed.
    // The VectorStore lane entry survives.
    let estate = coord.estate_for(&h).expect("estate for crash-window");
    let _unsealed = estate
        .expunge(&drawer.id, "crash-window-sim-s4", true, NOW2, false, AdjectiveSensitivity::Secret, false)
        .expect("estate expunge (no seal) for crash-window seed");

    // Lane entry must STILL exist after the crash-window (step 2 never ran).
    let mid_vecs = vs_ref
        .vectors_for_item(&drawer.id)
        .expect("vectors_for_item after crash-window");
    let has_distill_mid = mid_vecs.iter().any(|v| v.model_id == distill_lane);
    assert!(
        has_distill_mid,
        "lane entry must survive the crash-window (step 2 never ran); got model_ids {:?}",
        mid_vecs.iter().map(|v| &v.model_id).collect::<Vec<_>>()
    );

    // Run the sweep. With the fix, the re-delete block now scrubs the
    // distillation lane BEFORE attempting the corpus-model lane delete.
    let sweep_now = NOW2 + 1;
    let result = coord
        .run_expunge_integrity_sweep(&h, sweep_now)
        .expect("sweep must not fail fatally");

    assert_eq!(
        result.remediated_count, 1,
        "sweep must remediate the crash-window row; got {:?}",
        result
    );
    assert_eq!(
        result.orphaned_count, 0,
        "no rows should remain un-remediated; got {:?}",
        result
    );
    assert!(
        result.per_row_errors.is_empty(),
        "no per-row errors expected; got {:?}",
        result.per_row_errors
    );

    // Distillation lane entry must be gone after the sweep's re-delete.
    let after_vecs = vs_ref
        .vectors_for_item(&drawer.id)
        .expect("vectors_for_item after sweep");
    let has_distill_after = after_vecs.iter().any(|v| v.model_id == distill_lane);
    assert!(
        !has_distill_after,
        "distillation lane entry must be scrubbed by the sweep re-delete; got model_ids {:?}",
        after_vecs.iter().map(|v| &v.model_id).collect::<Vec<_>>()
    );
}
