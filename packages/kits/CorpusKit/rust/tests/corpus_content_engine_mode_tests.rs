// codechi:test rit
use std::sync::Arc;

use corpus_kit::{
    CorpusContentChangeBatch, CorpusContentConfiguration, CorpusContentEngine,
    CorpusContentEngineMode, CorpusContentId, CorpusContentRecord, CorpusContentSource,
    CorpusIndexUnitPolicy, CorpusKitError, CorpusOperatingMode, EmbeddingModelConfig,
};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage};
use uuid::Uuid;

struct EmptySource;

impl CorpusContentSource for EmptySource {
    fn record(&self, _id: &str) -> Result<Option<CorpusContentRecord>, CorpusKitError> {
        Ok(None)
    }

    fn changes(
        &self,
        _cursor: Option<&str>,
        _limit: usize,
    ) -> Result<CorpusContentChangeBatch, CorpusKitError> {
        Ok(CorpusContentChangeBatch::empty())
    }

    fn active_content_ids(&self) -> Result<Vec<CorpusContentId>, CorpusKitError> {
        Ok(Vec::new())
    }
}

fn in_memory_storage() -> Arc<dyn Storage> {
    let config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory);
    Arc::new(InMemoryStorage::new(config))
}

fn attached_engine() -> CorpusContentEngine {
    let storage = in_memory_storage();
    let config = CorpusContentConfiguration::new(
        CorpusOperatingMode::Attached,
        CorpusIndexUnitPolicy::WholeContent,
    )
    .unwrap();
    crate::common::schema_store::migrate_attached_profile(storage.as_ref());
    CorpusContentEngine::open(
        storage,
        config,
        Arc::new(EmptySource),
        vec![EmbeddingModelConfig::Deterministic],
    )
    .unwrap()
}

fn standalone_engine() -> CorpusContentEngine {
    CorpusContentEngine::standalone_on(
        in_memory_storage(),
        vec![EmbeddingModelConfig::Deterministic],
    )
    .unwrap()
}

#[test]
fn attached_engine_reports_attached_whole_content() {
    let mode: CorpusContentEngineMode = attached_engine().engine_mode();
    assert_eq!(mode.mode(), CorpusOperatingMode::Attached);
    assert_eq!(mode.index_unit(), CorpusIndexUnitPolicy::WholeContent);
}

#[test]
fn standalone_engine_reports_standalone_whole_content() {
    let mode: CorpusContentEngineMode = standalone_engine().engine_mode();
    assert_eq!(mode.mode(), CorpusOperatingMode::Standalone);
    assert_eq!(mode.index_unit(), CorpusIndexUnitPolicy::WholeContent);
}

#[test]
fn attached_and_standalone_modes_differ() {
    assert_ne!(attached_engine().engine_mode(), standalone_engine().engine_mode());
}
