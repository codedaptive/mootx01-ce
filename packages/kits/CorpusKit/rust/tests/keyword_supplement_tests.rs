// codechi:test rit
//! A whole-content record's keyword (BM25) document is its verbatim text plus
//! its ssc_facts supplement (`lexical_index_text`, CORPUSKIT_INTERFACE
//! § ssc_facts) on every path that writes one: the queue drain, the bulk
//! reindex, and the keyword-only reindex, which also repairs an index whose
//! documents were built without the supplement.
//!
//! The supplement-only words ("louvre", "cairo") appear in no record's text,
//! so a BM25 hit on them proves the supplement reached the posting lists.

use corpus_kit::{
    content_digest, lexical_index_text, ContentIndexJob, CorpusContentChange,
    CorpusContentChangeBatch, CorpusContentConfiguration, CorpusContentEngine, CorpusContentId,
    CorpusContentRecord, CorpusContentSource, CorpusIndexUnitPolicy, CorpusKitError,
    CorpusOperatingMode, EmbeddingModelConfig, KeywordReindexReport,
};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use uuid::Uuid;

const NOW: i64 = 1_700_000_000_000;

/// An attached source whose records' facts the test can change after the
/// index is built (the repair case: facts present, keyword documents built
/// before they were).
struct FactsSource {
    records: Mutex<Vec<CorpusContentRecord>>,
}

impl FactsSource {
    fn new(records: Vec<CorpusContentRecord>) -> Arc<Self> {
        Arc::new(Self { records: Mutex::new(records) })
    }

    fn set_facts(&self, id: &str, facts: Option<&str>) {
        let mut records = self.records.lock().unwrap();
        let record = records.iter_mut().find(|r| r.id == id).expect("known id");
        record.ssc_facts = facts.map(str::to_string);
    }
}

impl CorpusContentSource for FactsSource {
    fn record(&self, id: &str) -> Result<Option<CorpusContentRecord>, CorpusKitError> {
        Ok(self.records.lock().unwrap().iter().find(|r| r.id == id).cloned())
    }

    fn records_for(&self, ids: &[&str]) -> Result<HashMap<String, CorpusContentRecord>, CorpusKitError> {
        Ok(self
            .records
            .lock()
            .unwrap()
            .iter()
            .filter(|r| ids.contains(&r.id.as_str()))
            .map(|r| (r.id.clone(), r.clone()))
            .collect())
    }

    fn changes(&self, _cursor: Option<&str>, _limit: usize) -> Result<CorpusContentChangeBatch, CorpusKitError> {
        Ok(CorpusContentChangeBatch::empty())
    }

    fn active_content_ids(&self) -> Result<Vec<CorpusContentId>, CorpusKitError> {
        let mut ids: Vec<String> = self.records.lock().unwrap().iter().map(|r| r.id.clone()).collect();
        ids.sort();
        Ok(ids)
    }
}

fn record(id: &str, text: &str, facts: Option<&str>) -> CorpusContentRecord {
    CorpusContentRecord {
        id: id.to_string(),
        revision: 1,
        digest: content_digest(text),
        text: text.to_string(),
        filed_at_millis: 1_000,
        dense_composition_text: None,
        ssc_facts: facts.map(str::to_string),
    }
}

/// Three records: two carry facts whose words appear nowhere in any text.
fn records(with_facts: bool) -> Vec<CorpusContentRecord> {
    let facts = |f: &'static str| if with_facts { Some(f) } else { None };
    vec![
        record("m1", "We walked through the museum galleries all afternoon", facts("entity: louvre, place: paris")),
        record("m2", "Lunch with a friend near the river", facts("entity: snake, place: cairo")),
        record("m3", "A quiet evening reading at home", None),
    ]
}

fn open(source: &Arc<FactsSource>) -> Arc<CorpusContentEngine> {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::InMemory,
    )));
    let config =
        CorpusContentConfiguration::new(CorpusOperatingMode::Attached, CorpusIndexUnitPolicy::WholeContent).unwrap();
    Arc::new(
        CorpusContentEngine::open(
            storage,
            config,
            Arc::clone(source) as Arc<dyn CorpusContentSource>,
            vec![EmbeddingModelConfig::Deterministic],
        )
        .expect("open engine"),
    )
}

fn hit_ids(engine: &CorpusContentEngine, query: &str) -> Vec<String> {
    engine.bm25_top_k(query, 10).expect("bm25").into_iter().map(|(id, _)| id).collect()
}

fn scores(engine: &CorpusContentEngine, query: &str) -> Vec<(String, u32)> {
    // Bit patterns, so "the same documents" means the same BM25 scores exactly.
    engine.bm25_top_k(query, 10).expect("bm25").into_iter().map(|(id, s)| (id, s.to_bits())).collect()
}

#[test]
fn lexical_index_text_is_the_verbatim_text_plus_the_supplement() {
    let with = record("a", "plain words", Some("entity: louvre, place: paris"));
    assert_eq!(lexical_index_text(&with), "plain words entity: louvre, place: paris");
    let without = record("b", "plain words", None);
    assert_eq!(lexical_index_text(&without), "plain words");
}

#[test]
fn the_queue_drain_indexes_the_supplement() {
    let source = FactsSource::new(records(true));
    let engine = open(&source);
    engine.mount_ingest_queue().expect("mount content queue");
    let jobs: Vec<(ContentIndexJob, i64)> = ["m1", "m2", "m3"]
        .iter()
        .map(|id| {
            let text = source.record(id).unwrap().unwrap().text;
            let change = CorpusContentChange::Upsert { id: id.to_string(), revision: 1, digest: content_digest(&text) };
            (ContentIndexJob::from_change(&change, None), NOW)
        })
        .collect();
    engine.enqueue_change_batch(&jobs).expect("enqueue");
    engine.await_ingest_drain().expect("drain");
    assert_eq!(hit_ids(&engine, "louvre"), vec!["m1".to_string()]);
    assert_eq!(hit_ids(&engine, "cairo"), vec!["m2".to_string()]);
    // The verbatim text is still indexed beside the supplement.
    assert_eq!(hit_ids(&engine, "galleries"), vec!["m1".to_string()]);
    engine.drop_ingest_queue();
}

#[test]
fn the_bulk_reindex_indexes_the_supplement_and_is_idempotent() {
    let source = FactsSource::new(records(true));
    let engine = open(&source);
    engine.reindex(NOW).expect("first reindex");
    assert_eq!(hit_ids(&engine, "louvre"), vec!["m1".to_string()]);
    assert_eq!(hit_ids(&engine, "cairo"), vec!["m2".to_string()]);
    let first = scores(&engine, "louvre paris river evening");
    engine.reindex(NOW).expect("second reindex");
    assert_eq!(scores(&engine, "louvre paris river evening"), first);
}

#[test]
fn the_keyword_reindex_is_idempotent() {
    let source = FactsSource::new(records(true));
    let engine = open(&source);
    engine.reindex(NOW).expect("build the index");
    let before = scores(&engine, "louvre paris river evening");
    let report = engine.reindex_keywords().expect("first keyword pass");
    assert_eq!(report, KeywordReindexReport { reindexed: 3, missing: 0 });
    assert_eq!(scores(&engine, "louvre paris river evening"), before);
    let again = engine.reindex_keywords().expect("second keyword pass");
    assert_eq!(again, report);
    assert_eq!(scores(&engine, "louvre paris river evening"), before);
}

#[test]
fn the_keyword_reindex_repairs_an_index_built_without_the_supplement() {
    // The flaw: keyword documents composed from the text alone.
    let source = FactsSource::new(records(false));
    let engine = open(&source);
    engine.reindex(NOW).expect("build the index without facts");
    source.set_facts("m1", Some("entity: louvre, place: paris"));
    source.set_facts("m2", Some("entity: snake, place: cairo"));
    assert!(hit_ids(&engine, "louvre").is_empty(), "the supplement is not yet in the index");
    let states_before = engine.all_index_states().expect("states");

    let report = engine.reindex_keywords().expect("repair");

    assert_eq!(report, KeywordReindexReport { reindexed: 3, missing: 0 });
    assert_eq!(hit_ids(&engine, "louvre"), vec!["m1".to_string()]);
    assert_eq!(hit_ids(&engine, "cairo"), vec!["m2".to_string()]);
    // Keyword-only: no checkpoint moved, so nothing was re-imported or re-encoded.
    assert_eq!(engine.all_index_states().expect("states"), states_before);
    // The repaired index equals one built with the facts from the start.
    let fresh_source = FactsSource::new(records(true));
    let fresh = open(&fresh_source);
    fresh.reindex(NOW).expect("fresh build");
    assert_eq!(scores(&engine, "louvre paris river evening"), scores(&fresh, "louvre paris river evening"));
}

#[test]
fn a_checkpointed_id_without_a_source_record_is_counted_missing() {
    let source = FactsSource::new(records(true));
    let engine = open(&source);
    engine.reindex(NOW).expect("build the index");
    source.records.lock().unwrap().retain(|r| r.id != "m3");
    let report = engine.reindex_keywords().expect("pass");
    assert_eq!(report, KeywordReindexReport { reindexed: 2, missing: 1 });
}
