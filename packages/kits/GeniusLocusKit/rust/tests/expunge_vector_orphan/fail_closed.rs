// codechi:test rit
use genius_locus_kit::{VerbDispatchError, VerbError};
use locus_kit::filter::{Filter, RecallFrame};

use super::support::{cap_frame, make_vector_store, open_one, NOW};

// ---------------------------------------------------------------------------
// E3: standalone VectorStore without Corpus → CrossKitVectorDeleteFailed
// ---------------------------------------------------------------------------

/// When a standalone VectorStore is registered without a Corpus, `expunge`
/// raises `VerbError::CrossKitVectorDeleteFailed` rather than silently
/// succeeding with an orphaned vector. This is the fail-closed privacy
/// contract: no silent orphan.
///
/// Parity of Swift `expungeThrowsCrossKitVectorDeleteFailedWhenCorpusRemoveFails`.
#[test]
fn e3_expunge_fails_closed_when_vector_store_registered_without_corpus() {
    let (mut coord, h) = open_one();

    let drawer = coord
        .capture(&h, cap_frame("fail-closed probe content"), NOW)
        .expect("capture");

    // Register ONLY a standalone VectorStore, no Corpus. This is the defensive
    // branch: modelID is unavailable, so expunge must raise CrossKitVectorDeleteFailed
    // rather than silently proceeding.
    let vs = make_vector_store();
    coord.register_vector_store(&h, vs);

    let result = coord.expunge(&h, &drawer.id, "fail-closed probe", true, NOW, locus_kit::adjectives::AdjectiveSensitivity::Elevated, false);
    match result {
        Err(VerbDispatchError::Verb(VerbError::CrossKitVectorDeleteFailed {
            row_id,
            reason,
        })) => {
            assert_eq!(
                row_id, drawer.id,
                "CrossKitVectorDeleteFailed must carry the correct row_id"
            );
            assert!(
                !reason.is_empty(),
                "CrossKitVectorDeleteFailed must carry a non-empty reason"
            );
        }
        other => {
            panic!(
                "expected VerbError::CrossKitVectorDeleteFailed, got {:?}",
                other
            );
        }
    }
}

// ---------------------------------------------------------------------------
// E4: locusOnly estate — expunge succeeds, cross-kit step is a no-op
// ---------------------------------------------------------------------------

/// Expunge on an estate with no Corpus and no VectorStore registered
/// (`.locusOnly` equivalent) completes successfully. The cross-kit step
/// is skipped (no-op), not an error.
///
/// Parity of Swift `expungeOnLocusOnlyEstateSucceedsWithoutVectorCleanup`.
#[test]
fn e4_expunge_on_locusonly_estate_succeeds_without_vector_cleanup() {
    let (coord, h) = open_one();

    let drawer = coord
        .capture(&h, cap_frame("locusonly expunge probe"), NOW)
        .expect("capture");

    // No corpus, no vector store registered. Expunge must succeed cleanly.
    coord
        .expunge(&h, &drawer.id, "locusOnly test", true, NOW, locus_kit::adjectives::AdjectiveSensitivity::Elevated, false)
        .expect("expunge on locusOnly estate must succeed");

    // The drawer must not appear in active recall.
    let frame = RecallFrame::new(vec![Filter::Unconfirmed]);
    let rows = coord
        .recall(&h, frame, NOW)
        .expect("recall after locusOnly expunge");
    assert!(
        !rows.iter().any(|d| d.id == drawer.id),
        "expunged drawer must not appear in active recall"
    );
}
