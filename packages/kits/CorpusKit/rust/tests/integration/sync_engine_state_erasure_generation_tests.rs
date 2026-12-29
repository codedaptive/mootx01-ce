// The erasure check's every-generation read of the raw vectors table, on a real SQLite estate with
// two trainable spy models. Its fixtures are the unit program's sync engine state fixtures.
use std::sync::{Arc, Mutex};

use engram_lib::Engram;
use persistence_kit::{Column, StoragePredicate, TypedValue};

use crate::serial::shared_lock;
use crate::sync_engine_state_fixtures::*;

/// The erasure check reads the raw `vectors` table in every generation, for any payload kind. A
/// vector row for an erased id is planted in generation 0 and a shadow generation is published, so
/// the row is superseded; the count still finds it.
#[test]
fn erasure_check_catches_a_superseded_generation_row_left_for_an_erased_id() {
    let _guard = shared_lock();
    let estate = Estate::open("erasure-superseded-generation");
    let trace: Trace = Arc::new(Mutex::new(Vec::new()));
    let corpus = open_two_held_models(&estate.storage, &trace);
    corpus.ingest(TEXT_S, SOURCE_S, T_INGEST).expect("ingest S");
    let covered = chunk_ids(&estate.storage, SOURCE_S);
    assert_eq!(covered.len(), 1, "precondition: S has one covered chunk");
    hold_erasure_of(&estate.storage, SOURCE_S, "erasure-superseded-elsewhere", T_EXPUNGE);
    corpus.reconcile_erasure_derived_state().expect("clean up erased vectors");
    assert_eq!(held_row_count_every_generation(&estate.storage, &covered, MODEL_RI), 0, "precondition: cleanup removes covered rows");

    let vectors = corpus.shared_vector_store();
    assert_eq!(vectors.serving_generation(MODEL_RI).expect("read serving generation"), 0);
    vectors.add_vector(&covered[0].to_string(), &Engram::ZERO, MODEL_RI, "v1", T_EXPUNGE).expect("plant erased vector");
    vectors.begin_shadow_generation(&[MODEL_RI]).expect("begin shadow generation");
    vectors.publish_shadow_generation(&[MODEL_RI]).expect("publish shadow generation");
    assert_eq!(vectors.serving_generation(MODEL_RI).expect("read serving generation"), 1);
    // `vectors_for_item` returns serving-generation rows only, so the superseded row is read raw.
    let planted = StoragePredicate::And(vec![
        StoragePredicate::Eq(Column::new("vectors", "item_id"), TypedValue::Text(covered[0].to_string())),
        StoragePredicate::Eq(Column::new("vectors", "model_id"), TypedValue::Text(MODEL_RI.into())),
        StoragePredicate::Eq(Column::new("vectors", "generation"), TypedValue::Int(0)),
    ]);
    let rows = estate.storage.row_store().query("vectors", Some(&planted), &[], None, None).expect("read planted row");
    assert_eq!(rows.len(), 1, "precondition: the planted row is held in superseded generation 0");
    assert_eq!(
        held_row_count_every_generation(&estate.storage, &covered, MODEL_RI),
        1,
        "the erasure check misses a superseded-generation row left for an erased id"
    );
}
