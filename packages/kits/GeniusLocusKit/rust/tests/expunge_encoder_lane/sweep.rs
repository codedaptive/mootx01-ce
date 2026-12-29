// codechi:test rit
use std::sync::Arc;

use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::encoder_model_store::EncoderModelStore;

use super::support::{
    make_vector_store, open_one, register_corpus, registry_row, seed_two_drawers_with_span_rows, span_count, NOW2,
};

// ---------------------------------------------------------------------------
// L3: the integrity sweep scrubs the span rows of a crash-window row
// ---------------------------------------------------------------------------

/// Crash-window (step 1 ran, steps 2 and 3 never did) leaves the span rows
/// in place; the sweep's re-delete must remove them. Twin of Swift
/// `sweepScrubsEncoderLaneSpanRows`.
#[test]
fn l3_sweep_scrubs_encoder_lane_span_rows() {
    let (mut coord, h, storage) = open_one();
    register_corpus(&mut coord, &h);
    let vs = make_vector_store();
    let vs_ref = Arc::clone(&vs);
    coord.register_vector_store(&h, vs);
    EncoderModelStore::new(storage)
        .upsert(&registry_row())
        .expect("upsert encoder_models row");

    let (erase_id, keep_id) = seed_two_drawers_with_span_rows(&coord, &h, &vs_ref);

    // Crash-window: tombstone WITHOUT sealing; step 2 never runs.
    let estate = coord.estate_for(&h).expect("estate");
    let _unsealed = estate
        .expunge(&erase_id, "crash-window-sim-l3", true, NOW2, false, AdjectiveSensitivity::Secret, false)
        .expect("estate expunge (no seal)");
    assert_eq!(span_count(&vs_ref, &erase_id), 2, "span rows survive the crash window");

    let result = coord
        .run_expunge_integrity_sweep(&h, NOW2 + 1)
        .expect("sweep must not fail fatally");
    assert_eq!(result.remediated_count, 1, "sweep remediates the crash-window row; got {result:?}");
    assert_eq!(result.orphaned_count, 0, "got {result:?}");
    assert!(result.per_row_errors.is_empty(), "got {:?}", result.per_row_errors);

    assert_eq!(
        span_count(&vs_ref, &erase_id),
        0,
        "the sweep must delete the crash-window row's span rows under the encoder lane"
    );
    assert_eq!(span_count(&vs_ref, &keep_id), 2, "a sibling's span rows survive the sweep");
}
