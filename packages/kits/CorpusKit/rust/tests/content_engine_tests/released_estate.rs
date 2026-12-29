// codechi:test rit
use super::*;

/// SPEC I-21; GENIUSLOCUSKIT_SPEC I-26; twin: releasedEstateIngestTakesNoLaneOneClaimOrRow
#[test]
fn released_estate_ingest_takes_no_lane_one_claim_or_row() {
    use synapsekit::{VectorRepresentationClaims, VectorRepresentationKey};

    let (engine, store, storage) = released_float_estate();
    store.put("harbour ferry and lantern", "new-record", NOW + 1).unwrap();
    engine.index_content("new-record", NOW + 1).unwrap();

    let claims = VectorRepresentationClaims::new(Arc::clone(&storage));
    assert!(!claims.claims(corpus_kit::CLAIMS_CONSUMER).unwrap().contains(
        &VectorRepresentationKey::new("random-indexing-v1", "1.1.0", 1),
    ));
    let lane_one = StoragePredicate::And(vec![
        StoragePredicate::Eq(Column::new("vectors", "model_id"), TypedValue::Text("random-indexing-v1".into())),
        StoragePredicate::Eq(Column::new("vectors", "vector_index"), TypedValue::Int(1)),
    ]);
    assert_eq!(storage.row_store().count("vectors", Some(&lane_one)).unwrap(), 0);
    let indexed = common::serving_lane_zero_row(&storage, "new-record");
    assert_eq!(storage.row_store().count("vectors", Some(&indexed)).unwrap(), 1);
}

/// SPEC I-21; GENIUSLOCUSKIT_SPEC I-26; twin: releasedEstateBatchIndexTakesNoLaneOneClaimOrRow
#[test]
fn released_estate_batch_index_takes_no_lane_one_claim_or_row() {
    use synapsekit::{VectorRepresentationClaims, VectorRepresentationKey};

    let (engine, store, storage) = released_float_estate();
    store.put("harbour ferry and lantern", "new-record", NOW + 1).unwrap();
    engine.reindex(NOW + 1).unwrap();

    let claims = VectorRepresentationClaims::new(Arc::clone(&storage));
    assert!(!claims.claims(corpus_kit::CLAIMS_CONSUMER).unwrap().contains(
        &VectorRepresentationKey::new("random-indexing-v1", "1.1.0", 1),
    ));
    let lane_one = StoragePredicate::And(vec![
        StoragePredicate::Eq(Column::new("vectors", "model_id"), TypedValue::Text("random-indexing-v1".into())),
        StoragePredicate::Eq(Column::new("vectors", "vector_index"), TypedValue::Int(1)),
    ]);
    assert_eq!(storage.row_store().count("vectors", Some(&lane_one)).unwrap(), 0);
    let indexed = StoragePredicate::And(vec![
        StoragePredicate::Eq(Column::new("vectors", "model_id"), TypedValue::Text("random-indexing-v1".into())),
        StoragePredicate::Eq(Column::new("vectors", "vector_index"), TypedValue::Int(0)),
        StoragePredicate::Eq(Column::new("vectors", "item_id"), TypedValue::Text("new-record".into())),
    ]);
    assert_eq!(storage.row_store().count("vectors", Some(&indexed)).unwrap(), 1);
}

/// SPEC I-21; GENIUSLOCUSKIT_SPEC I-26; twin: releasedEstateDrainTakesNoLaneOneClaimOrRow
#[test]
fn released_estate_drain_takes_no_lane_one_claim_or_row() {
    use synapsekit::{VectorRepresentationClaims, VectorRepresentationKey};

    let (engine, store, storage) = released_float_estate();
    let engine = Arc::new(engine);
    let record = store.put("harbour ferry and lantern", "queued-record", NOW + 1).unwrap();
    let job = ContentIndexJob::from_change(
        &CorpusContentChange::Upsert {
            id: record.id,
            revision: record.revision,
            digest: record.digest,
        },
        None,
    );
    engine.enqueue_change(&job, NOW + 1).unwrap();
    engine.drain_content_queue_once().unwrap();
    // Enqueue mounts a worker; stop and join it after the manual drain.
    engine.drop_ingest_queue();

    let claims = VectorRepresentationClaims::new(Arc::clone(&storage));
    assert!(!claims.claims(corpus_kit::CLAIMS_CONSUMER).unwrap().contains(
        &VectorRepresentationKey::new("random-indexing-v1", "1.1.0", 1),
    ));
    let lane_one = StoragePredicate::And(vec![
        StoragePredicate::Eq(Column::new("vectors", "model_id"), TypedValue::Text("random-indexing-v1".into())),
        StoragePredicate::Eq(Column::new("vectors", "vector_index"), TypedValue::Int(1)),
    ]);
    assert_eq!(storage.row_store().count("vectors", Some(&lane_one)).unwrap(), 0);
    let indexed = common::serving_lane_zero_row(&storage, "queued-record");
    assert_eq!(storage.row_store().count("vectors", Some(&indexed)).unwrap(), 1);
}

/// SPEC I-21; GENIUSLOCUSKIT_SPEC I-26; twin: releasedEstateBackfillTakesNoLaneOneClaimOrRow
#[test]
fn released_estate_backfill_takes_no_lane_one_claim_or_row() {
    use synapsekit::{VectorRepresentationClaims, VectorRepresentationKey};

    let (engine, _store, storage) = released_float_estate();
    let seed_a_coverage = StoragePredicate::And(vec![
        StoragePredicate::Eq(Column::new("corpus_provider_coverage", "content_id"), TypedValue::Text("seed-a".into())),
        StoragePredicate::Eq(Column::new("corpus_provider_coverage", "model_id"), TypedValue::Text("random-indexing-v1".into())),
    ]);
    assert_eq!(storage.row_store().delete("corpus_provider_coverage", &seed_a_coverage).unwrap(), 1);
    let model_coverage = StoragePredicate::Eq(
        Column::new("corpus_provider_coverage", "model_id"),
        TypedValue::Text("random-indexing-v1".into()),
    );
    assert_eq!(storage.row_store().count("corpus_provider_coverage", Some(&model_coverage)).unwrap(), 1);

    assert_eq!(engine.backfill_provider_coverage(NOW + 1, 500).unwrap(), 1);
    let claims = VectorRepresentationClaims::new(Arc::clone(&storage));
    assert!(!claims.claims(corpus_kit::CLAIMS_CONSUMER).unwrap().contains(
        &VectorRepresentationKey::new("random-indexing-v1", "1.1.0", 1),
    ));
    let lane_one = StoragePredicate::And(vec![
        StoragePredicate::Eq(Column::new("vectors", "model_id"), TypedValue::Text("random-indexing-v1".into())),
        StoragePredicate::Eq(Column::new("vectors", "vector_index"), TypedValue::Int(1)),
    ]);
    assert_eq!(storage.row_store().count("vectors", Some(&lane_one)).unwrap(), 0);
}

/// SPEC I-21; GENIUSLOCUSKIT_SPEC I-26; twin: releasedEstateRecomposeWritesNoLaneOneRow
#[test]
fn released_estate_recompose_writes_no_lane_one_row() {
    use synapsekit::{VectorRepresentationClaims, VectorRepresentationKey};

    let (engine, _store, storage) = released_float_estate();
    assert!(engine.recompose_dense_vector("seed-a").unwrap());

    let claims = VectorRepresentationClaims::new(Arc::clone(&storage));
    assert!(!claims.claims(corpus_kit::CLAIMS_CONSUMER).unwrap().contains(
        &VectorRepresentationKey::new("random-indexing-v1", "1.1.0", 1),
    ));
    let lane_one = StoragePredicate::And(vec![
        StoragePredicate::Eq(Column::new("vectors", "model_id"), TypedValue::Text("random-indexing-v1".into())),
        StoragePredicate::Eq(Column::new("vectors", "vector_index"), TypedValue::Int(1)),
    ]);
    assert_eq!(storage.row_store().count("vectors", Some(&lane_one)).unwrap(), 0);
}
