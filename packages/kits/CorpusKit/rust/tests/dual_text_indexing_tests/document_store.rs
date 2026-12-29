// codechi:test zit
use super::*;

// ─── CorpusDocumentStore standalone mode tests ────────────────────────────────

#[test]
fn document_store_round_trip_without_dense_text() {
    let storage = in_memory_storage();
    crate::common::schema_store::migrate_standalone_profile(storage.as_ref(), false);
    let store = CorpusDocumentStore::new(Arc::clone(&storage));

    let rec = store.put("hello world", "doc1", NOW).unwrap();
    assert_eq!(rec.text, "hello world");
    assert!(rec.dense_composition_text.is_none());
    assert_eq!(rec.effective_dense_text(), "hello world");

    let fetched = store.record("doc1").unwrap().expect("record must exist");
    assert_eq!(fetched.text, "hello world");
    assert!(fetched.dense_composition_text.is_none());
}

#[test]
fn document_store_round_trip_with_dense_text() {
    let storage = in_memory_storage();
    crate::common::schema_store::migrate_standalone_profile(storage.as_ref(), false);
    let store = CorpusDocumentStore::new(Arc::clone(&storage));

    let rec = store
        .put_with_dense_text("lexical content", Some("dense content"), "doc1", NOW)
        .unwrap();
    assert_eq!(rec.text, "lexical content");
    assert_eq!(rec.dense_composition_text.as_deref(), Some("dense content"));
    assert_eq!(rec.effective_dense_text(), "dense content");

    let fetched = store.record("doc1").unwrap().expect("record must exist");
    assert_eq!(fetched.text, "lexical content");
    assert_eq!(fetched.dense_composition_text.as_deref(), Some("dense content"));
    assert_eq!(fetched.effective_dense_text(), "dense content");
}

#[test]
fn document_store_idempotent_when_both_texts_match() {
    // Both lexical text AND dense text must match for the call to be a no-op.
    // If either changes, the revision must bump.
    let storage = in_memory_storage();
    crate::common::schema_store::migrate_standalone_profile(storage.as_ref(), false);
    let store = CorpusDocumentStore::new(Arc::clone(&storage));

    let first = store
        .put_with_dense_text("lexical", Some("dense"), "doc1", NOW)
        .unwrap();
    assert_eq!(first.revision, 1);

    // Identical call — must be a no-op (revision stays at 1).
    let second = store
        .put_with_dense_text("lexical", Some("dense"), "doc1", NOW + 1)
        .unwrap();
    assert_eq!(second.revision, 1);
}

#[test]
fn document_store_revision_bumps_when_dense_text_changes() {
    let storage = in_memory_storage();
    crate::common::schema_store::migrate_standalone_profile(storage.as_ref(), false);
    let store = CorpusDocumentStore::new(Arc::clone(&storage));

    let first = store
        .put_with_dense_text("same lexical text", Some("dense v1"), "doc1", NOW)
        .unwrap();
    assert_eq!(first.revision, 1);

    // Lexical text unchanged, dense text changed — revision MUST bump.
    let second = store
        .put_with_dense_text("same lexical text", Some("dense v2"), "doc1", NOW + 1)
        .unwrap();
    assert_eq!(second.revision, 2);
    assert_eq!(second.dense_composition_text.as_deref(), Some("dense v2"));
}

#[test]
fn document_store_records_for_batch_read_includes_dense_text() {
    let storage = in_memory_storage();
    crate::common::schema_store::migrate_standalone_profile(storage.as_ref(), false);
    let store = CorpusDocumentStore::new(Arc::clone(&storage));

    store.put_with_dense_text("alpha lexical", Some("alpha dense"), "doc-a", NOW).unwrap();
    store.put("beta only lexical", "doc-b", NOW).unwrap();

    let batch = store.records_for(&["doc-a", "doc-b"]).unwrap();
    let a = batch.get("doc-a").expect("doc-a must exist");
    assert_eq!(a.effective_dense_text(), "alpha dense");
    let b = batch.get("doc-b").expect("doc-b must exist");
    assert_eq!(b.effective_dense_text(), "beta only lexical"); // fallback
}
