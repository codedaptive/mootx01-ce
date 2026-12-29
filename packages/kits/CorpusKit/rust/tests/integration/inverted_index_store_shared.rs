use std::sync::Arc;
use corpus_kit::{Algorithm, BM25Parameters, Corpus, CorpusContentStore, CorpusDocumentStore, EmbeddingModelConfig, InvertedIndexStore};
use crate::scratch::ScratchDir;
use crate::setup::{open_engine, NOW};
use crate::sqlite_storage::sqlite;

#[test]
fn a_corpus_write_reaches_the_shared_store_resident() {
    let scratch = ScratchDir::new("shared-index-corpus");
    let storage = sqlite(&scratch.file("estate.sqlite3"));
    let writer = Corpus::open_many(Arc::clone(&storage), vec![EmbeddingModelConfig::Deterministic]).unwrap();
    writer.ingest("harbour lantern", "seed", NOW).unwrap();
    let reader = InvertedIndexStore::open_for_storage(&storage).unwrap();
    assert_eq!(reader.top_k(&["harbour".into()], 10, BM25Parameters::default(), Algorithm::BlockMaxWand).unwrap().len(), 1);
    writer.ingest("distinctive quokka", "new-source", NOW + 1).unwrap();
    assert_eq!(reader.top_k(&["quokka".into()], 10, BM25Parameters::default(), Algorithm::BlockMaxWand).unwrap().len(), 1);
}

#[test]
fn a_content_engine_write_reaches_another_engine_handles_resident() {
    let scratch = ScratchDir::new("shared-index-engine");
    let storage = sqlite(&scratch.file("estate.sqlite3"));
    let writer = open_engine(&storage);
    let reader = open_engine(&storage);
    let documents = CorpusDocumentStore::new(Arc::clone(&storage));
    documents.put("harbour lantern", "seed", NOW).unwrap();
    writer.index_content("seed", NOW).unwrap();
    assert_eq!(reader.bm25_top_k("harbour", 10).unwrap().iter().map(|hit| hit.0.as_str()).collect::<Vec<_>>(), vec!["seed"]);
    documents.put("distinctive quokka", "new-content", NOW + 1).unwrap();
    writer.index_content("new-content", NOW + 1).unwrap();
    assert_eq!(reader.bm25_top_k("quokka", 10).unwrap().iter().map(|hit| hit.0.as_str()).collect::<Vec<_>>(), vec!["new-content"]);
}
