// codechi:test zit
use super::*;

/// G-5a: PPMI delta-fold positive.
///
/// After an initial full train, one pending reference is introduced and the
/// second `train_trainable_slots` call (with force=true, as the drift gate
/// does) must take the counts path (CountsDeltaFold { folded: 1 }), without
/// re-training from corpus text.

/// G-5a-RI: RI behavior on the training-path dispatch.
///
/// RI reports `counts_delta_fold_safe()=false` because its f32 running sums
/// are not commutative. With a pending delta, dispatch (force=true, as the
/// drift gate does) must record DeltaNotFoldSafe and take the corpus path,
/// not the delta-fold path.
#[test]
fn g5a_ri_counts_path_delta_not_fold_safe() {
    let storage = in_memory_storage();
    let source = MutableSource::new();
    source.put("doc-a", "the quick brown fox");
    source.put("doc-b", "jumps over the lazy dog");

    let engine = open_attached_engine(
        &storage,
        Arc::clone(&source) as Arc<dyn CorpusContentSource>,
        vec![ri_config()],
    );

    // First train: corpus path (FirstTrain — no persisted basis).
    engine.train_trainable_slots(NOW, false).expect("first train");

    // Add a document and a pending ref.
    source.put("doc-c", "rust concurrency primitives");
    let counts_store = CorpusProviderCountsStore::new(Arc::clone(&storage));
    let row_store = storage.row_store();
    counts_store
        .upsert_reference_into(
            &PersistedCountsReference {
                model_id: "random-indexing-v1".into(),
                model_version: "1.1.0".into(),
                content_id: "doc-c".into(),
                revision: 1,
                digest: content_digest("rust concurrency primitives"),
                updated_at_millis: NOW,
                flags: 0,
                growth_term_digests: Vec::new(),
            },
            &row_store,
        )
        .expect("insert pending ref");

    // Second train: force=true (drift gate). RI → DeltaNotFoldSafe (corpus path).
    engine.train_trainable_slots(NOW, true).expect("second train");
    let decisions = engine.training_path_decisions();
    assert_eq!(
        decisions.get("random-indexing-v1"),
        Some(&TrainingPathDecision::Corpus(CorpusPathReason::DeltaNotFoldSafe)),
        "RI with a pending delta must take the corpus path (DeltaNotFoldSafe)"
    );
}
