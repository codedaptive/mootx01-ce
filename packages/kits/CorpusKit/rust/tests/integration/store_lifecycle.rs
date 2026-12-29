// codechi:test zit
use crate::setup::inverted_index::*;
use crate::setup::bm25_overlay::words as tokens;
use corpus_kit::{Algorithm, BM25Parameters, InvertedIndexStore};
use persistence_kit::IsolationLevel;

#[test]
fn store_close_reopen_retains_state() {
    let estate = TempEstate::new("roundtrip");

    {
        let store = InvertedIndexStore::open_for_storage(&estate.storage()).expect("open store");
        store.index("persistent-1", &tokens(&["persistent", "data", "storage"])).unwrap();
        store.index("persistent-2", &tokens(&["data", "analysis", "machine"])).unwrap();
    }

    {
        let store = InvertedIndexStore::open_for_storage(&estate.storage()).expect("reopen store");
        assert_eq!(store.document_count().expect("document count"), 2, "state must persist across reopen");
        let hits = store.top_k(&tokens(&["data"]), 5, BM25Parameters::default(), Algorithm::Wand).expect("keyword recall");
        assert!(!hits.is_empty(), "persisted index must answer queries after reopen");
    }
}

#[test]
fn an_index_built_during_a_rolled_back_transaction_is_not_served_after_it() {
    let estate = TempEstate::new("rollback-cache");
    let storage = estate.storage();
    let store = InvertedIndexStore::open_for_storage(&storage).expect("open store");
    store.index("kept", &tokens(&["stable", "words"])).expect("index kept");
    let words = tokens(&["phantom", "words"]);
    store.begin_writes();
    let rolled_back = storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        store.index_into("phantom-doc", &words, txn.row_store().as_ref())?;
        let seen = store.top_k(&tokens(&["phantom"]), 5, BM25Parameters::default(), Algorithm::Wand).expect("keyword recall");
        assert_eq!(seen.len(), 1, "the open transaction's row is visible on the one connection");
        Err(persistence_kit::StorageError::BackendError { underlying: "caller aborts".into() })
    });
    assert!(rolled_back.is_err());
    store.abandon_writes();
    let after = store.top_k(&tokens(&["phantom"]), 5, BM25Parameters::default(), Algorithm::Wand).expect("keyword recall");
    assert!(after.is_empty(), "the rolled-back posting must not be served: {after:?}");
    let kept = store.top_k(&tokens(&["stable"]), 5, BM25Parameters::default(), Algorithm::Wand).expect("keyword recall");
    assert_eq!(kept.len(), 1);
}
