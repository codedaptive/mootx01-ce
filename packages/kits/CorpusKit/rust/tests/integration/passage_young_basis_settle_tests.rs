//! Young-basis passage queue settlement; Swift twin: Tests/Integration/
//! CorpusKitIntegrationTests/PassageYoungBasisSettleTests.swift.
//! Compiles only with standalone-passages, which the extra test set declared in rust/Cargo.toml
//! [package.metadata.moot-test] extra-test-features lists.
//! Twins PassageYoungBasisSettleTests.passageDrainSettlesYoungBasisAndReplies; the drain's reply count is not asserted here because the mounted drain worker would race a drain_content_queue_once call.

use std::sync::Arc;

use corpus_kit::CLAIMS_CONSUMER;
use persistence_kit::{Column, StoragePredicate, TypedValue};
use synapsekit::{VectorRepresentationClaims, VectorRepresentationKey};

use super::setup::{enqueue_and_assert_settled, fixture, MODEL, VERSION};

/// SPEC I-21; twin: passageDrainSettlesYoungBasisAndReplies (reply count not asserted here; see the header)
/// A passage drain settles the young basis through the reindex pass and completes its job.
#[test]
fn passage_drain_settles_young_basis() {
    let (engine, documents, storage) = fixture();
    enqueue_and_assert_settled(&engine, &documents, &storage);
}

/// SPEC I-21; GENIUSLOCUSKIT_SPEC I-26; twin: releasedEstatePassageSettleTakesNoLaneOneClaimOrRow
#[test]
fn released_estate_passage_settle_takes_no_lane_one_claim_or_row() {
    let (engine, documents, storage) = fixture();
    let claims = VectorRepresentationClaims::new(Arc::clone(&storage));
    let lane_one_key = VectorRepresentationKey::new(MODEL, VERSION, 1);
    let lane_one_rows = StoragePredicate::And(vec![
        StoragePredicate::Eq(Column::new("vectors", "model_id"), TypedValue::Text(MODEL.into())),
        StoragePredicate::Eq(Column::new("vectors", "vector_index"), TypedValue::Int(1)),
    ]);
    assert!(claims.claims(CLAIMS_CONSUMER).unwrap().contains(&lane_one_key));
    assert!(storage.row_store().count("vectors", Some(&lane_one_rows)).unwrap() > 0);
    claims.release_claim(CLAIMS_CONSUMER, &lane_one_key).unwrap();
    storage.row_store().delete("vectors", &lane_one_rows).unwrap();
    assert!(!claims.claims(CLAIMS_CONSUMER).unwrap().contains(&lane_one_key));
    assert_eq!(storage.row_store().count("vectors", Some(&lane_one_rows)).unwrap(), 0);

    enqueue_and_assert_settled(&engine, &documents, &storage);
    assert!(!claims.claims(CLAIMS_CONSUMER).unwrap().contains(&lane_one_key));
    assert_eq!(storage.row_store().count("vectors", Some(&lane_one_rows)).unwrap(), 0);
}
