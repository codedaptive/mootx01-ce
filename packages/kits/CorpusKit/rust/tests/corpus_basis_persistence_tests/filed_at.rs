// codechi:test zit
use super::*;

#[test]
fn ingest_preserves_vector_filed_at_milliseconds() {
    let _g = shared_lock();
    let (path, _scratch) = scratch_path();
    let corpus = fresh_ri_corpus(storage_at(&path));
    // Two distinct documents give RI a non-degenerate basis and a live float lane.
    corpus.ingest(RI_DOCS[1], "filed-at-ingest-seed", 1_700_000_000_000).expect("seed ingest");
    corpus.ingest(RI_DOCS[0], "filed-at-ingest", 1_700_000_000_123).expect("ingest");
    assert_vector_filed_at(&path, "filed-at-ingest", "2023-11-14T22:13:20.123Z");
}

#[test]
fn ingest_batch_preserves_each_vector_filed_at_milliseconds() {
    let _g = shared_lock();
    let (path, _scratch) = scratch_path();
    let corpus = fresh_ri_corpus(storage_at(&path));
    corpus.ingest_batch(&[
        (RI_DOCS[0].into(), "filed-at-first".into(), 1_700_000_000_123),
        (RI_DOCS[1].into(), "filed-at-second".into(), 1_700_000_000_457),
    ]).expect("ingest_batch");
    assert_vector_filed_at(&path, "filed-at-first", "2023-11-14T22:13:20.123Z");
    assert_vector_filed_at(&path, "filed-at-second", "2023-11-14T22:13:20.457Z");
}

#[test]
fn reindex_preserves_vector_filed_at_milliseconds() {
    let _g = shared_lock();
    let (path, _scratch) = scratch_path();
    let corpus = fresh_ri_corpus(storage_at(&path));
    // Keep both representation writes live when reindex rebuilds the RI basis.
    corpus.ingest(RI_DOCS[1], "filed-at-reindex-seed", 1_700_000_000_000).expect("seed ingest");
    corpus.ingest(RI_DOCS[0], "filed-at-reindex", 1_700_000_000_123).expect("ingest");
    corpus.reindex(1_700_000_100_789).expect("reindex");
    assert_vector_filed_at(&path, "filed-at-reindex", "2023-11-14T22:15:00.789Z");
    assert_vector_filed_at(&path, "filed-at-reindex-seed", "2023-11-14T22:15:00.789Z");
}
