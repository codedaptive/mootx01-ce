// codechi:test zit
use crate::setup::inverted_index::*;
use corpus_kit::{Algorithm, BM25Parameters, InvertedIndexStore};
use persistence_kit::IsolationLevel;

#[test]
fn index_batch_is_one_commit_and_a_failing_record_is_left_out_alone() {
    let estate = TempEstate::new("batch");
    let store = InvertedIndexStore::open_for_storage(&estate.storage()).expect("open store");
    let tokens = |word: &str| vec![word.to_string(), "shared".to_string()];

    store.index("solo-a", &tokens("alpha")).expect("index solo-a");
    store.index("solo-b", &tokens("beta")).expect("index solo-b");
    assert_eq!(store.durable_commit_count(), 2);

    let other = persistence_kit::sqlite_open_v2(estate.path(), rusqlite::OpenFlags::default())
        .expect("sqlite initialisation refused")
        .expect("open second connection");
    other
        .execute_batch(
            "CREATE TRIGGER iix_bad BEFORE INSERT ON iix_doclens WHEN NEW.item_id = 'bad' \
             BEGIN SELECT RAISE(ABORT, 'injected failure'); END;",
        )
        .expect("create trigger");

    let before = store.durable_commit_count();
    let (one, two, three) = (tokens("one"), tokens("two"), tokens("three"));
    let failed = store
        .index_batch(&[("good-1", one.as_slice()), ("bad", two.as_slice()), ("good-2", three.as_slice())])
        .expect("batch commits");
    assert_eq!(failed, vec!["bad".to_string()]);
    assert_eq!(
        store.durable_commit_count() - before,
        1,
        "three records in a batch are one durable commit"
    );

    let count = |item: &str| -> i64 {
        other
            .query_row(
                "SELECT COUNT(*) FROM iix_termfreqs WHERE item_id = ?1",
                [item],
                |row| row.get(0),
            )
            .expect("count")
    };
    assert_eq!(count("good-1"), 2);
    assert_eq!(count("good-2"), 2);
    assert_eq!(count("bad"), 0, "the failing record leaves no term rows behind");
}

#[test]
fn index_into_commits_and_rolls_back_with_the_callers_transaction() {
    let estate = TempEstate::new("into");
    let storage = estate.storage();
    let store = InvertedIndexStore::open_for_storage(&storage).expect("open store");
    let words = vec!["joined".to_string(), "transaction".to_string()];

    let mut changes = Vec::new();
    store.begin_writes();
    storage
        .transaction(IsolationLevel::Serializable, &mut |txn| {
            changes.clear();
            changes.push(store.index_into("kept", &words, txn.row_store().as_ref())?);
            Ok(())
        })
        .expect("commit");
    store.commit_writes(&changes);
    store.begin_writes();
    let rolled_back = storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        store.index_into("dropped", &words, txn.row_store().as_ref())?;
        Err(persistence_kit::StorageError::BackendError { underlying: "caller aborts".into() })
    });
    assert!(rolled_back.is_err());
    store.abandon_writes();

    assert_eq!(store.durable_commit_count(), 0, "the caller's transaction is not the store's commit");
    let hits = store.top_k(&words, 5, BM25Parameters::default(), Algorithm::Wand).expect("keyword recall");
    let ids: Vec<&str> = hits.iter().map(|h| h.item_id.as_str()).collect();
    assert_eq!(ids, vec!["kept"], "only the committed record is indexed");
}

#[test]
fn a_term_table_larger_than_one_load_page_loads_whole() {
    let estate = TempEstate::new("pages");
    let storage = estate.storage();
    let store = InvertedIndexStore::open_for_storage(&storage).expect("open store");
    let docs: Vec<(String, Vec<String>)> = (0..50_001)
        .map(|n| (format!("doc-{n:05}"), vec!["common".to_string(), format!("unique{n}")]))
        .collect();
    let mut changes = Vec::with_capacity(docs.len());
    store.begin_writes();
    storage
        .transaction(IsolationLevel::Serializable, &mut |txn| {
            changes.clear();
            let rows = txn.row_store();
            for (id, words) in &docs {
                changes.push(store.index_into(id, words, rows.as_ref())?);
            }
            Ok(())
        })
        .expect("index corpus");
    store.commit_writes(&changes);
    drop(changes);
    assert_eq!(store.document_count().expect("document count"), 50_001);
    let probes = (0..50_001).step_by(997).chain([50_000, 9_999]);
    for n in probes {
        let hits = store.top_k(&[format!("unique{n}")], 1, BM25Parameters::default(), Algorithm::Wand).expect("keyword recall");
        assert_eq!(hits.len(), 1, "doc {n} must load");
        assert_eq!(hits[0].item_id, format!("doc-{n:05}"));
    }
}

#[test]
fn index_batch_returns_a_storage_fault_instead_of_blaming_documents() {
    let estate = TempEstate::new("fault");
    let store = InvertedIndexStore::open_for_storage(&estate.storage()).expect("open store");
    let other = persistence_kit::sqlite_open_v2(estate.path(), rusqlite::OpenFlags::default())
        .expect("sqlite initialisation refused")
        .expect("open second connection");
    other
        .execute_batch(
            "CREATE TRIGGER iix_all BEFORE INSERT ON iix_doclens \
             BEGIN SELECT RAISE(ABORT, 'storage fault'); END;",
        )
        .expect("create trigger");
    let words = vec!["any".to_string()];
    let items: Vec<(String, Vec<String>)> = (0..20).map(|n| (format!("doc-{n}"), words.clone())).collect();
    let refs: Vec<(&str, &[String])> = items.iter().map(|(id, w)| (id.as_str(), w.as_slice())).collect();
    let outcome = store.index_batch(&refs);
    assert!(outcome.is_err(), "a storage fault is an error, not 20 failed documents: {outcome:?}");
    assert_eq!(store.durable_commit_count(), 0);
}
