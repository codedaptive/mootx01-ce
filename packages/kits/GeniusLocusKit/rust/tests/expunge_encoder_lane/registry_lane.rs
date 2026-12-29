// codechi:test rit
use std::sync::Arc;

use locus_kit::encoder_model_store::EncoderModelStore;

use super::support::{
    make_vector_store, open_one, register_corpus, registry_row, seed_two_drawers_with_span_rows, span_count, NOW2,
};

// ---------------------------------------------------------------------------
// L1: expunge scrubs the span rows under an encoder_models registry id
// ---------------------------------------------------------------------------

/// Pre-fix the two span rows survived the expunge (only the distillation and
/// corpus-model lanes were deleted). Twin of Swift
/// `expungeScrubsRegistryEncoderLaneSpanRows`.
#[test]
fn l1_expunge_scrubs_registry_encoder_lane_span_rows() {
    let (mut coord, h, storage) = open_one();
    register_corpus(&mut coord, &h);
    let vs = make_vector_store();
    let vs_ref = Arc::clone(&vs);
    coord.register_vector_store(&h, vs);
    EncoderModelStore::new(storage)
        .upsert(&registry_row())
        .expect("upsert encoder_models row");
    assert!(coord.registered_span_encoder(&h).is_none(), "L1 runs on the registry path alone");

    let (erase_id, keep_id) = seed_two_drawers_with_span_rows(&coord, &h, &vs_ref);

    let outcome = coord
        .expunge(&h, &erase_id, "encoder lane test", true, NOW2, locus_kit::adjectives::AdjectiveSensitivity::Elevated, false)
        .expect("expunge");
    assert!(outcome.refused_sibling_ids.is_empty());

    assert_eq!(
        span_count(&vs_ref, &erase_id),
        0,
        "expunge must delete the erased drawer's span rows under the encoder lane"
    );
    assert_eq!(span_count(&vs_ref, &keep_id), 2, "a sibling's span rows survive the erase");
}
