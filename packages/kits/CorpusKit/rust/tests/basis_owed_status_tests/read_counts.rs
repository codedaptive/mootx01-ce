// codechi:test zit
use super::*;

#[test]
fn owed_check_reads_no_basis_payload_and_no_state_rows() {
    let (storage, counters, _guard) = make_scratch_storage();
    let source = MapSource::new();
    seed(&source, 60);
    let engine = make_engine(storage.clone(), source.clone());
    engine.reindex(NOW_MILLIS).expect("reindex");

    // Control: the full load does read payload rows, so the counter is live.
    let (version, _) = reference_basis(&storage);
    counters.reset();
    BasisStore::new(storage.clone()).load(RI_MODEL_ID, &version).expect("load");
    assert!(counters.basis_payload_rows.load(Ordering::SeqCst) >= 1, "control read");
    let _ = reference_indexed_count(&storage);
    assert!(counters.index_state_rows.load(Ordering::SeqCst) >= 60, "control state read");

    // Polling the check, as the status poll does, reads neither.
    counters.reset();
    for _ in 0..5 {
        assert!(!engine.basis_retrain_owed().expect("owed"));
    }
    assert_eq!(counters.basis_payload_rows.load(Ordering::SeqCst), 0, "no basis payload read");
    assert_eq!(counters.index_state_rows.load(Ordering::SeqCst), 0, "no state row read");
}

#[test]
fn trained_chunk_count_reads_only_metadata_and_matches_load() {
    let (storage, counters, _guard) = make_scratch_storage();
    let store = BasisStore::with_chunk_limit(storage.clone(), 16);
    storage.migrate(&BasisStore::schema_declaration()).expect("migrate");

    assert_eq!(store.trained_chunk_count("m", "1").expect("read"), None, "no row");

    let row = corpus_kit::PersistedBasis {
        model_id: "m".into(),
        model_version: "1".into(),
        basis: (0..100u8).collect(), // 7 parts at a 16-byte limit
        trained_at_secs: 1_750_000_000,
        trained_chunk_count: 42,
    };
    store.upsert(&row).expect("upsert");

    counters.reset();
    assert_eq!(store.trained_chunk_count("m", "1").expect("read"), Some(42));
    assert_eq!(counters.basis_payload_rows.load(Ordering::SeqCst), 0);
    assert_eq!(
        store.load("m", "1").expect("load").map(|b| b.trained_chunk_count),
        Some(42)
    );
    assert_eq!(store.trained_chunk_count("m", "other").expect("read"), None, "other version");
}

/// Content-count aggregate: `count_excluding` equals the read-every-row count,
/// with and without the feed-cursor sentinel row present.
#[test]
fn indexed_state_count_is_one_aggregate_and_excludes_the_sentinel() {
    let (storage, counters, _guard) = make_scratch_storage();
    let source = MapSource::new();
    seed(&source, 30);
    let engine = make_engine(storage.clone(), source.clone());
    engine.reindex(NOW_MILLIS).expect("reindex");
    let expected = reference_indexed_count(&storage);
    assert_eq!(expected, 30);

    let store = corpus_kit::CorpusIndexStateStore::new(storage.clone());
    counters.reset();
    assert_eq!(store.count_excluding(FEED_CURSOR_ROW_ID).expect("count"), expected);
    assert_eq!(counters.index_state_rows.load(Ordering::SeqCst), 0);
}

/// Engine `count()` equals the listed active count on a store holding active,
/// soft-removed and feed-cursor rows, and reads no state row.
#[test]
fn engine_count_is_one_aggregate_over_active_rows() {
    let (storage, counters, _guard) = make_scratch_storage();
    let source = MapSource::new();
    seed(&source, 30);
    let engine = make_engine(storage.clone(), source.clone());
    engine.reindex(NOW_MILLIS).expect("reindex");
    let store = corpus_kit::CorpusIndexStateStore::new(storage.clone());
    let ids = engine.indexed_content_ids().expect("ids");
    store.soft_remove(&ids[0], NOW_MILLIS, false).expect("soft remove");
    store
        .advance(&corpus_kit::CorpusIndexState {
            content_id: FEED_CURSOR_ROW_ID.to_string(),
            revision: 0,
            digest: String::new(),
            index_version: 0,
            applied_cursor: Some("c1".to_string()),
            updated_at_millis: NOW_MILLIS,
            operational_bitmap: 0,
        })
        .expect("cursor row");
    let listed = engine.indexed_content_ids().expect("ids").len();
    assert_eq!(listed, 29);
    counters.reset();
    assert_eq!(engine.count().expect("count"), listed);
    assert_eq!(counters.index_state_rows.load(Ordering::SeqCst), 0);
}
