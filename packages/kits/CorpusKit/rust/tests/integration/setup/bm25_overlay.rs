use std::sync::Arc;
use corpus_kit::{Algorithm, BM25Parameters, InvertedIndexStore};
use persistence_kit::{IsolationLevel, Storage};
use crate::raw_connection::raw;
use crate::scratch::ScratchDir;
use crate::sqlite_storage::sqlite;

pub(crate) fn words(terms: &[&str]) -> Vec<String> {
    terms.iter().map(|term| (*term).to_owned()).collect()
}

pub(crate) fn estate() -> (ScratchDir, Arc<dyn Storage>, Arc<InvertedIndexStore>) {
    let scratch = ScratchDir::new("bm25-overlay");
    let storage = sqlite(&scratch.file("estate.sqlite3"));
    let store = InvertedIndexStore::open_for_storage(&storage).unwrap();
    for (id, tokens) in [("a", vec!["oldonly", "common"]), ("b", vec!["common", "blue"]),
        ("c", vec!["common"]), ("d", vec!["blue"]), ("e", vec!["green"]),
        ("f", vec!["common", "green"])] {
        store.index(id, &words(&tokens)).unwrap();
    }
    store.top_k(&words(&["common"]), 10, BM25Parameters::default(), Algorithm::BlockMaxWand).unwrap();
    (scratch, storage, store)
}

pub(crate) fn hide_tables(scratch: &ScratchDir) {
    raw(&scratch.file("estate.sqlite3")).execute_batch(
        "ALTER TABLE iix_termfreqs RENAME TO hidden_termfreqs; ALTER TABLE iix_doclens RENAME TO hidden_doclens"
    ).unwrap();
}

pub(crate) fn joined(store: &InvertedIndexStore, storage: &Arc<dyn Storage>, id: &str, tokens: &[&str]) {
    store.begin_writes();
    let mut changes = Vec::new();
    storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        changes.push(store.index_into(id, &words(tokens), txn.row_store().as_ref())?);
        Ok(())
    }).unwrap();
    store.commit_writes(&changes);
}
