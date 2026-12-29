// codechi:test zit
use crate::setup::bm25_overlay::*;
use crate::setup::inverted_index::{doclen_rows, termfreq_rows};
use corpus_kit::{Algorithm, BM25Parameters, BM25Weighting, InvertedIndexStore, KeywordCorpusCounts};
use persistence_kit::{IsolationLevel, StorageError};

#[test]
fn a_keyword_write_reloads_nothing() {
    let (scratch, storage, store) = estate();
    store.index("new", &words(&["target", "target"])).unwrap();
    store.index("a", &words(&["target", "target", "target"])).unwrap();
    joined(&store, &storage, "joined", &["target"]);
    store.remove("b").unwrap();
    let (index, mapping) = store.build_index(BM25Parameters::default()).unwrap();
    let terms = words(&["target", "common", "oldonly"]);
    let expected = index.exhaustive_scan(&BM25Weighting::query_pairs(&terms, &mapping), 100);
    let target = index.exhaustive_scan(&BM25Weighting::query_pairs(&words(&["target"]), &mapping), 100);
    assert_eq!(target.iter().map(|hit| hit.item_id.as_str()).collect::<Vec<_>>(), ["a", "new", "joined"]);
    assert!(!expected.iter().any(|hit| hit.item_id == "b"));
    hide_tables(&scratch);
    assert_eq!(store.top_k(&terms, 100, BM25Parameters::default(), Algorithm::BlockMaxWand).unwrap(), expected);
    assert!(store.top_k(&words(&["oldonly"]), 100, BM25Parameters::default(), Algorithm::BlockMaxWand).unwrap().is_empty());
}

#[test]
fn a_rolled_back_write_leaves_no_trace() {
    let (scratch, storage, store) = estate();
    let state = || store.inspect_resident(|resident| {
        let resident = resident.unwrap();
        (resident.document_count(), resident.total_length(), resident.overlay_document_count(),
         resident.tombstone_count(), resident.document_frequency("common"), resident.document_frequency("newterm"))
    });
    let before = state();
    let terms = words(&["common", "oldonly"]);
    let hits = store.top_k(&terms, 100, BM25Parameters::default(), Algorithm::BlockMaxWand).unwrap();
    store.begin_writes();
    let result = storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        store.index_into("new", &words(&["common", "newterm"]), txn.row_store().as_ref())?;
        store.index_into("a", &words(&["newterm"]), txn.row_store().as_ref())?;
        Err(StorageError::BackendError { underlying: "requested rollback".into() })
    });
    assert!(result.is_err());
    store.abandon_writes();
    assert_eq!(state(), before);
    hide_tables(&scratch);
    assert_eq!(store.top_k(&terms, 100, BM25Parameters::default(), Algorithm::BlockMaxWand).unwrap(), hits);
}

#[test]
fn main_plus_overlay_ranks_like_a_fresh_build() {
    let (_scratch, storage, store) = estate();
    store.index("new", &words(&["target", "common"])).unwrap();
    store.index("a", &words(&["target", "target", "blue"])).unwrap();
    joined(&store, &storage, "joined", &["green", "common"]);
    joined(&store, &storage, "d", &["target"]);
    store.remove("b").unwrap();
    store.index("c", &[]).unwrap();
    assert!(store.inspect_resident(|resident| resident.map(|r| r.overlay_document_count() > 0).unwrap_or(false)));
    let (index, mapping) = store.build_index(BM25Parameters::default()).unwrap();
    for terms in [words(&["common"]), words(&["blue", "green"]), words(&["target", "common"]),
                  words(&["oldonly"]), words(&["missing"])] {
        let query = BM25Weighting::query_pairs(&terms, &mapping);
        for k in [1, 3, 10, 100] {
            let expected = index.exhaustive_scan(&query, k);
            for algorithm in [Algorithm::Wand, Algorithm::BlockMaxWand] {
                assert_eq!(store.top_k(&terms, k, BM25Parameters::default(), algorithm).unwrap(), expected,
                           "terms={terms:?}, k={k}, algorithm={algorithm:?}");
            }
            let allowed = |id: &str| ["a", "e", "joined"].contains(&id);
            assert_eq!(store.top_k_within(&terms, k, BM25Parameters::default(), &allowed).unwrap(),
                       index.scoped_top_k(&query, k, &allowed), "terms={terms:?}, k={k}");
        }
    }
}

#[test]
fn shard_merge_keeps_resident() {
    let (scratch, storage, store) = estate();
    let (shard_dir, shard, source) = estate();
    for id in ["a", "new", "excluded"] {
        source.index(id, &words(&["target"])).unwrap();
    }
    shard.close().unwrap();
    let items = ["a", "new"].map(|id| (id.to_owned(), [("target".to_owned(), 1)].into(), 1));
    store.merge_shard(&shard_dir.file("estate.sqlite3"), &items).unwrap();
    let rows = termfreq_rows(&storage);
    assert!(!rows.iter().any(|(term, id, _)| term == "oldonly" || id == "excluded"));
    assert!(!doclen_rows(&storage).iter().any(|(id, _)| id == "excluded"));
    assert_eq!(store.inspect_resident(|r| r.map(|r| r.overlay_document_count())), Some(2));
    let (index, mapping) = store.build_index(BM25Parameters::default()).unwrap();
    let terms = words(&["target", "oldonly"]);
    let expected = index.exhaustive_scan(&BM25Weighting::query_pairs(&terms, &mapping), 10);
    assert_eq!(expected.iter().map(|hit| hit.item_id.as_str()).collect::<Vec<_>>(), ["a", "new"]);
    hide_tables(&scratch);
    assert_eq!(store.top_k(&terms, 10, BM25Parameters::default(), Algorithm::BlockMaxWand).unwrap(), expected);
    assert!(store.top_k(&words(&["oldonly"]), 10, BM25Parameters::default(), Algorithm::Wand).unwrap().is_empty());

    let (shard_dir, shard, source) = estate();
    source.clear_all().unwrap();
    let items = [("a", ["alpha", "gamma"]), ("b", ["gamma", "delta"])].map(|(id, terms)| {
        source.index(id, &words(&terms)).unwrap();
        (id.to_owned(), terms.map(|term| (term.to_owned(), 1)).into(), 2)
    });
    shard.close().unwrap();
    let target = crate::sqlite_storage::sqlite(&scratch.file("counts.sqlite3"));
    let store = InvertedIndexStore::open_for_storage(&target).unwrap();
    for existing_b in [false, true] {
        store.clear_all().unwrap();
        store.index("a", &words(&["alpha", "beta"])).unwrap();
        if existing_b { store.index("b", &words(&["beta"])).unwrap(); }
        assert!(store.inspect_resident(|resident| resident.is_none()));
        store.merge_shard(&shard_dir.file("estate.sqlite3"), &items).unwrap();
        assert_eq!(store.corpus_counts(), Some(KeywordCorpusCounts {
            documents: 2, total_length: 4, postings: 4, distinct_terms: 3,
        }), "existing_b={existing_b}");
    }
}
