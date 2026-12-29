// Dual-text indexing tests, one subject per child module (declared at the end of this file).
//! Dual-text indexing: lexical text for BM25, dense composition text for the float lane.
//!
//! Covers both content provider modes:
//!   - Standalone (CorpusDocumentStore owns canonical text; put_with_dense_text stores it)
//!   - Source-protocol (StaticContentSource carries dense_composition_text; attached engine uses it)

use corpus_kit::{
    content_digest, CorpusContentChange, CorpusContentChangeBatch, CorpusContentConfiguration,
    CorpusContentEngine, CorpusContentId, CorpusContentRecord, CorpusContentSource,
    CorpusContentStore, CorpusDocumentStore, CorpusIndexUnitPolicy, CorpusKitError,
    CorpusOperatingMode, EmbeddingModelConfig,
};
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage};
use persistence_kit::inmemory::InMemoryStorage;
use std::collections::HashMap;
use std::sync::Arc;
use uuid::Uuid;

const NOW: i64 = 1_700_000_000_000;

// ─── Storage helper ──────────────────────────────────────────────────────────

fn in_memory_storage() -> Arc<dyn Storage> {
    let config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory);
    Arc::new(InMemoryStorage::new(config))
}

/// Create an in-memory standalone engine + document store ready for use.
fn make_standalone_with_store() -> (CorpusContentEngine, Arc<CorpusDocumentStore>, Arc<dyn Storage>) {
    let storage = in_memory_storage();
    let config = CorpusContentConfiguration::new(
        CorpusOperatingMode::Standalone,
        CorpusIndexUnitPolicy::WholeContent,
    )
    .unwrap();
    crate::common::schema_store::migrate_standalone_profile(storage.as_ref(), false);
    let store = Arc::new(CorpusDocumentStore::new(Arc::clone(&storage)));
    let engine = CorpusContentEngine::open(
        Arc::clone(&storage),
        config,
        Arc::clone(&store) as Arc<dyn CorpusContentSource>,
        vec![EmbeddingModelConfig::Deterministic],
    )
    .expect("open engine");
    (engine, store, storage)
}

/// A minimal in-memory content source that carries records verbatim,
/// including any dense_composition_text, standing in for a GLK adapter path.
struct DualTextStaticSource {
    records: Vec<CorpusContentRecord>,
}

impl DualTextStaticSource {
    fn new(records: Vec<CorpusContentRecord>) -> Arc<Self> {
        Arc::new(Self { records })
    }
}

impl CorpusContentSource for DualTextStaticSource {
    fn record(&self, id: &str) -> Result<Option<CorpusContentRecord>, CorpusKitError> {
        Ok(self.records.iter().find(|r| r.id == id).cloned())
    }

    fn records_for(&self, ids: &[&str]) -> Result<HashMap<String, CorpusContentRecord>, CorpusKitError> {
        Ok(self
            .records
            .iter()
            .filter(|r| ids.contains(&r.id.as_str()))
            .map(|r| (r.id.clone(), r.clone()))
            .collect())
    }

    fn changes(
        &self,
        _cursor: Option<&str>,
        _limit: usize,
    ) -> Result<CorpusContentChangeBatch, CorpusKitError> {
        Ok(CorpusContentChangeBatch::empty())
    }

    fn active_content_ids(&self) -> Result<Vec<CorpusContentId>, CorpusKitError> {
        let mut ids: Vec<String> = self.records.iter().map(|r| r.id.clone()).collect();
        ids.sort();
        Ok(ids)
    }
}

struct RecordingDenseProvider {
    seen: Arc<std::sync::Mutex<Vec<String>>>,
}

impl synapsekit::EmbeddingProvider for RecordingDenseProvider {
    fn model_id(&self) -> &str { "recompose-recording" }
    fn model_version(&self) -> &str { "1" }
    fn embed(&self, _text: &str) -> Result<engram_lib::Engram, synapsekit::SynapseKitError> {
        Ok(engram_lib::Engram::ZERO)
    }
    fn embed_float(&self, text: &str) -> Result<Vec<f32>, synapsekit::SynapseKitError> {
        self.seen.lock().unwrap().push(text.to_string());
        Ok(if text == "dense summary" { vec![0.0, 1.0] } else { vec![1.0, 0.0] })
    }
}

mod recompose_and_record;
mod document_store;
mod attached_and_standalone_ingest;
