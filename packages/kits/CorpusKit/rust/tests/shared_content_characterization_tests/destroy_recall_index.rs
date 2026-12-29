// codechi:test rit
// Corpus::destroy_recall_index: the teardown is ownership-scoped and spares other lanes' rows.
use crate::serial::shared_lock;

use super::support::*;

// ── 4. Ownership-scoped deletion in the lifecycle path ──────────────────────────────

#[test]
fn destroy_recall_index_spares_unrelated_model_rows() {
    let _guard = shared_lock();
    let (corpus, storage) = make_corpus_with_storage();
    corpus
        .ingest(
            "Corpus content whose derived rows may be destroyed.",
            "drawer-own",
            NOW_MILLIS,
        )
        .expect("ingest");

    // Seed a vector row under a model ID this corpus NEVER wrote — standing
    // in for another lane's representation in the shared estate storage.
    let unrelated = engram_lib::Engram::new(0x1111, 0x2222, 0x3333, 0x4444);
    corpus
        .shared_vector_store()
        .add_vector("drawer-own", &unrelated, "unrelated-lane-v1", "1.0.0", NOW_MILLIS)
        .expect("seed unrelated vector");

    corpus.destroy_recall_index().expect("destroy");

    // The teardown is ownership-scoped:
    // exactly the corpus's own chunk-keyed rows go; the unrelated lane's
    // row survives the corpus teardown.
    let survivors = storage
        .row_store()
        .count("vectors", None)
        .expect("count vectors");
    assert_eq!(survivors, 1);
}
