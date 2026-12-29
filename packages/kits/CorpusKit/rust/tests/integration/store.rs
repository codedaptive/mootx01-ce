// codechi:test zit
use crate::setup::inverted_index::*;
use crate::setup::bm25_overlay::words as tokens;
use corpus_kit::{Algorithm, BM25Parameters, InvertedIndexStore};
use persistence_kit::IsolationLevel;

#[test]
fn failed_deletes_roll_back_both_index_tables() {
    let estate = TempEstate::new("delete-rollback");
    let storage = estate.storage();
    let store = InvertedIndexStore::open_for_storage(&storage).unwrap();
    store.index("doc-1", &tokens(DOC1_V1)).unwrap();
    store.index("doc-2", &tokens(DOC2)).unwrap();
    let terms = termfreq_rows(&storage);
    let lengths = doclen_rows(&storage);
    assert_eq!(terms, expected_v1_termfreqs());
    assert_eq!(lengths, dl_rows(&[("doc-1", 4), ("doc-2", 2)]));
    let connection = persistence_kit::sqlite_open_v2(estate.path(), rusqlite::OpenFlags::default())
        .unwrap().unwrap();
    connection.execute_batch(
        "CREATE TRIGGER refuse_doclen_delete BEFORE DELETE ON iix_doclens \
         BEGIN SELECT RAISE(ABORT, 'injected delete failure'); END;"
    ).unwrap();
    assert!(store.remove("doc-1").is_err());
    assert_eq!(termfreq_rows(&storage), terms);
    assert_eq!(doclen_rows(&storage), lengths);
    assert!(store.clear_all().is_err());
    assert_eq!(termfreq_rows(&storage), terms);
    assert_eq!(doclen_rows(&storage), lengths);
}

#[test]
fn store_index_and_query() {
    let (store, _estate) = open_sqlite_store();

    store.index("item-1", &tokens(&["cat", "cat", "dog"])).unwrap();
    store.index("item-2", &tokens(&["cat", "bird"])).unwrap();
    store.index("item-3", &tokens(&["dog", "dog", "dog", "bird"])).unwrap();

    let hits = store.top_k(&tokens(&["cat", "dog"]), 2, BM25Parameters::default(), Algorithm::BlockMaxWand).expect("keyword recall");

    assert_eq!(hits.len(), 2, "should return 2 hits");
    assert_eq!(hits[0].item_id, "item-1", "item-1 (cat+dog) must rank first");
    assert!(hits[0].impact > 0.0, "score must be positive");
}

#[test]
fn store_remove_drops_doc() {
    let (store, _estate) = open_sqlite_store();

    store.index("ephemeral", &tokens(&["unique", "rare", "keyword"])).unwrap();
    assert_eq!(store.document_count().expect("document count"), 1);

    let before = store.top_k(&tokens(&["unique"]), 5, BM25Parameters::default(), Algorithm::Wand).expect("keyword recall");
    assert!(!before.is_empty(), "should find doc before removal");

    store.remove("ephemeral").unwrap();
    assert_eq!(store.document_count().expect("document count"), 0);

    let after = store.top_k(&tokens(&["unique"]), 5, BM25Parameters::default(), Algorithm::Wand).expect("keyword recall");
    assert!(after.is_empty(), "should not find removed doc");
}

#[test]
fn store_reindex_replaces_content() {
    let (store, _estate) = open_sqlite_store();

    store.index("mutable", &tokens(&["original", "content"])).unwrap();
    let before = store.top_k(&tokens(&["original"]), 5, BM25Parameters::default(), Algorithm::Wand).expect("keyword recall");
    assert!(!before.is_empty(), "original must be findable");

    store.index("mutable", &tokens(&["completely", "different", "text"])).unwrap();

    let after_old = store.top_k(&tokens(&["original"]), 5, BM25Parameters::default(), Algorithm::Wand).expect("keyword recall");
    assert!(after_old.is_empty(), "original must be gone after re-index");

    let after_new = store.top_k(&tokens(&["different"]), 5, BM25Parameters::default(), Algorithm::Wand).expect("keyword recall");
    assert!(!after_new.is_empty(), "new term must be findable after re-index");

    assert_eq!(store.document_count().expect("document count"), 1, "doc count must stay 1 after re-index");
}

#[test]
fn store_reindex_replaces_every_row_on_each_backend() {
    for (backend, storage, _estate) in replace_backends() {
        let store = InvertedIndexStore::open_for_storage(&storage).expect("open store");

        store.index("doc-1", &tokens(DOC1_V1)).unwrap();
        store.index("doc-2", &tokens(DOC2)).unwrap();
        assert_eq!(termfreq_rows(&storage), expected_v1_termfreqs(), "{backend}: first index termfreqs");
        assert_eq!(doclen_rows(&storage), dl_rows(&[("doc-1", 4), ("doc-2", 2)]), "{backend}: first index doclens");

        store.index("doc-1", &tokens(DOC1_V2)).unwrap();
        assert_eq!(termfreq_rows(&storage), expected_v2_termfreqs(), "{backend}: re-index termfreqs");
        assert_eq!(doclen_rows(&storage), dl_rows(&[("doc-1", 5), ("doc-2", 2)]), "{backend}: re-index doclens");
        let gamma = store.top_k(&tokens(&["gamma"]), 5, BM25Parameters::default(), Algorithm::Wand).expect("keyword recall");
        let ids: Vec<&str> = gamma.iter().map(|h| h.item_id.as_str()).collect();
        assert_eq!(ids, vec!["doc-2"], "{backend}: doc-1 dropped gamma on re-index");

        store.index("doc-1", &[]).unwrap();
        assert_eq!(
            termfreq_rows(&storage),
            tf_rows(&[("beta", "doc-2", 1), ("gamma", "doc-2", 1)]),
            "{backend}: empty re-index leaves doc-1 no term rows"
        );
        assert_eq!(doclen_rows(&storage), dl_rows(&[("doc-2", 2)]), "{backend}: empty re-index leaves doc-1 no length row");
    }
}

#[test]
fn index_into_twice_in_one_transaction_keeps_the_second_version() {
    for (backend, storage, _estate) in replace_backends() {
        let store = InvertedIndexStore::open_for_storage(&storage).expect("open store");
        store.index("doc-2", &tokens(DOC2)).unwrap();
        let gamma = || store.top_k(&tokens(&["gamma"]), 10, BM25Parameters::default(), Algorithm::Wand)
            .unwrap().into_iter().map(|hit| hit.item_id).collect::<Vec<_>>();
        assert_eq!(gamma(), ["doc-2"]);
        let (v1, v2) = (tokens(DOC1_V1), tokens(DOC1_V2));
        let mut changes = Vec::new();
        store.begin_writes();
        storage.transaction(IsolationLevel::Serializable, &mut |txn| {
            changes.clear();
            let rows = txn.row_store();
            changes.push(store.index_into("doc-1", &v1, rows.as_ref())?);
            changes.push(store.index_into("doc-1", &v2, rows.as_ref())?);
            Ok(())
        }).unwrap_or_else(|e| panic!("{backend}: one transaction, two versions: {e:?}"));
        store.commit_writes(&changes);
        assert_eq!(store.inspect_resident(|r| r.map(|r| (r.overlay_document_count(), r.total_length()))), Some((1, 7)));
        assert_eq!(gamma(), ["doc-2"]);
        assert_eq!(termfreq_rows(&storage), expected_v2_termfreqs(), "{backend}: termfreqs");
        assert_eq!(doclen_rows(&storage), dl_rows(&[("doc-1", 5), ("doc-2", 2)]), "{backend}: doclens");
    }
}

#[test]
fn index_batch_with_a_repeated_item_keeps_the_later_version() {
    for (backend, storage, _estate) in replace_backends() {
        let store = InvertedIndexStore::open_for_storage(&storage).expect("open store");
        let (v1, v2, d2) = (tokens(DOC1_V1), tokens(DOC1_V2), tokens(DOC2));
        let failed = store
            .index_batch(&[("doc-1", v1.as_slice()), ("doc-2", d2.as_slice()), ("doc-1", v2.as_slice())])
            .unwrap_or_else(|e| panic!("{backend}: batch commits: {e:?}"));
        assert!(failed.is_empty(), "{backend}: no document set aside, got {failed:?}");
        assert_eq!(termfreq_rows(&storage), expected_v2_termfreqs(), "{backend}: termfreqs");
        assert_eq!(doclen_rows(&storage), dl_rows(&[("doc-1", 5), ("doc-2", 2)]), "{backend}: doclens");
    }
}
