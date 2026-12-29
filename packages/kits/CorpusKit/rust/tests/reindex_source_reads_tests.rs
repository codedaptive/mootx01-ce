// codechi:test rit
//! A retrain reads its sources a batch at a time: the whole-content
//! re-embed resolves each batch of ids with one `records_for` call, never a
//! `record` call per id (on the attached path every `record` is a drawer
//! query, so a per-id read costs one query per drawer of the estate).

use corpus_kit::{
    content_digest, CorpusContentChangeBatch, CorpusContentConfiguration, CorpusContentEngine,
    CorpusContentId, CorpusContentRecord, CorpusContentSource, CorpusIndexUnitPolicy,
    CorpusKitError, CorpusOperatingMode, EmbeddingModelConfig,
};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage};
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use uuid::Uuid;

const NOW: i64 = 1_700_000_000_000;

/// An attached source that counts its single-id and batched reads.
struct CountingSource {
    records: Vec<CorpusContentRecord>,
    single: AtomicUsize,
    batched: AtomicUsize,
}

impl CorpusContentSource for CountingSource {
    fn record(&self, id: &str) -> Result<Option<CorpusContentRecord>, CorpusKitError> {
        self.single.fetch_add(1, Ordering::SeqCst);
        Ok(self.records.iter().find(|r| r.id == id).cloned())
    }

    fn records_for(&self, ids: &[&str]) -> Result<HashMap<String, CorpusContentRecord>, CorpusKitError> {
        self.batched.fetch_add(1, Ordering::SeqCst);
        Ok(self.records.iter().filter(|r| ids.contains(&r.id.as_str()))
            .map(|r| (r.id.clone(), r.clone())).collect())
    }

    fn changes(&self, _cursor: Option<&str>, _limit: usize) -> Result<CorpusContentChangeBatch, CorpusKitError> {
        Ok(CorpusContentChangeBatch::empty())
    }

    fn active_content_ids(&self) -> Result<Vec<CorpusContentId>, CorpusKitError> {
        let mut ids: Vec<String> = self.records.iter().map(|r| r.id.clone()).collect();
        ids.sort();
        Ok(ids)
    }
}

#[test]
fn whole_content_reindex_reads_sources_a_batch_at_a_time() {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(
        EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory)));
    let config = CorpusContentConfiguration::new(CorpusOperatingMode::Attached, CorpusIndexUnitPolicy::WholeContent).unwrap();
    let records: Vec<CorpusContentRecord> = (0..30).map(|i| {
        let text = format!("harbour ferry note {i} about the tide and the crossing");
        CorpusContentRecord { id: format!("doc-{i:02}"), revision: 1, digest: content_digest(&text),
            text, filed_at_millis: 1_000, dense_composition_text: None, ssc_facts: None }
    }).collect();
    let source = Arc::new(CountingSource { records, single: AtomicUsize::new(0), batched: AtomicUsize::new(0) });
    let engine = CorpusContentEngine::open(storage, config, source.clone() as Arc<dyn CorpusContentSource>,
        vec![EmbeddingModelConfig::Deterministic]).expect("open engine");
    engine.reindex(NOW).expect("reindex");
    assert_eq!(source.single.load(Ordering::SeqCst), 0, "no source record is read one id at a time");
    assert!(source.batched.load(Ordering::SeqCst) >= 1, "the re-embed reads its batch through records_for");
    assert_eq!(engine.all_index_states().unwrap().len(), 30, "every source is indexed, as before");
}
