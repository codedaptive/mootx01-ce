//! The dense-text tests' recording provider, record source and engine opener, shared by the
//! unit program's `dense_text_excludes_facts_tests` and the integration program's
//! `dense_text_drain_tests`.

use corpus_kit::{
    content_digest, CorpusContentChangeBatch, CorpusContentConfiguration, CorpusContentEngine,
    CorpusContentId, CorpusContentRecord, CorpusContentSource, CorpusIndexUnitPolicy,
    CorpusKitError, CorpusOperatingMode, EmbeddingModelConfig,
};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use uuid::Uuid;

pub const NOW: i64 = 1_700_000_000_000;
pub const MODEL: &str = "dense-text-recording";

pub struct RecordingDenseProvider {
    seen: Arc<Mutex<Vec<String>>>,
}

impl synapsekit::EmbeddingProvider for RecordingDenseProvider {
    fn model_id(&self) -> &str { MODEL }
    fn model_version(&self) -> &str { "1" }
    fn embed(&self, text: &str) -> Result<engram_lib::Engram, synapsekit::SynapseKitError> {
        Ok(if text == "plain words" {
            engram_lib::Engram::new(1, 0, 0, 0)
        } else {
            engram_lib::Engram::new(0, 1, 0, 0)
        })
    }
    fn embed_float(&self, text: &str) -> Result<Vec<f32>, synapsekit::SynapseKitError> {
        self.seen.lock().unwrap().push(text.to_string());
        Ok(if text == "plain words" { vec![1.0, 0.0] } else { vec![0.0, 1.0] })
    }
}

pub struct Source(Vec<CorpusContentRecord>);

impl CorpusContentSource for Source {
    fn record(&self, id: &str) -> Result<Option<CorpusContentRecord>, CorpusKitError> {
        Ok(self.0.iter().find(|record| record.id == id).cloned())
    }
    fn records_for(&self, ids: &[&str]) -> Result<HashMap<String, CorpusContentRecord>, CorpusKitError> {
        Ok(self.0.iter().filter(|record| ids.contains(&record.id.as_str()))
            .map(|record| (record.id.clone(), record.clone())).collect())
    }
    fn changes(&self, _cursor: Option<&str>, _limit: usize) -> Result<CorpusContentChangeBatch, CorpusKitError> {
        Ok(CorpusContentChangeBatch::empty())
    }
    fn active_content_ids(&self) -> Result<Vec<CorpusContentId>, CorpusKitError> {
        Ok(self.0.iter().map(|record| record.id.clone()).collect())
    }
}

pub fn record(id: &str, dense: Option<&str>) -> CorpusContentRecord {
    CorpusContentRecord {
        id: id.to_string(),
        revision: 1,
        digest: content_digest("plain words"),
        text: "plain words".to_string(),
        filed_at_millis: 1_000,
        dense_composition_text: dense.map(str::to_string),
        ssc_facts: Some("entity: louvre, place: paris".to_string()),
    }
}

pub fn open(records: Vec<CorpusContentRecord>) -> (Arc<CorpusContentEngine>, Arc<Mutex<Vec<String>>>) {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(EstateConfiguration::new(
        Uuid::new_v4(), BackendConfiguration::InMemory,
    )));
    let seen = Arc::new(Mutex::new(Vec::new()));
    let engine = CorpusContentEngine::open(
        storage,
        CorpusContentConfiguration::new(CorpusOperatingMode::Attached, CorpusIndexUnitPolicy::WholeContent).unwrap(),
        Arc::new(Source(records)),
        vec![EmbeddingModelConfig::Pretrained {
            provider: Box::new(RecordingDenseProvider { seen: Arc::clone(&seen) }),
        }],
    ).unwrap();
    seen.lock().unwrap().clear();
    (Arc::new(engine), seen)
}
