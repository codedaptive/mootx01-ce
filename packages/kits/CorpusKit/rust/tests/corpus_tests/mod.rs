// Corpus tests, one subject per child module (declared at the end of this file).
//! Integration tests for `Corpus` — the unified RAG entry point.
//!
//! Uses `InMemoryStorage` for the
//! storage backend and `EmbeddingModelConfig::Deterministic` for the
//! provider (no model bundle required). Confirms results on the shared test vectors.
//!
//! INTELLECTUS LOCK: All tests that call corpus.ingest, corpus.recall, or
//! corpus.remove hold the shared lock (tests/serial) for their entire duration.
//! Corpus.ingest internally calls BundleStore.insert (which emits
//! corpuskit.ingest.* metrics) and VectorStore.add_vector (which emits
//! synapsekit.* metrics) when monitoring is enabled. The telemetry tests hold
//! the lock exclusively, so none has a capturing sink installed while these run.

use corpus_kit::{Corpus, CorpusKitError, EmbeddingModelConfig};
use engram_lib::Engram;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage};
use std::sync::Arc;
use synapsekit::{EmbeddingProvider, SynapseKitError};
use uuid::Uuid;

use crate::serial::shared_lock;

fn make_corpus() -> Corpus {
    let config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory);
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(config));
    Corpus::open(storage, EmbeddingModelConfig::Deterministic)
        .expect("Corpus::open must succeed with InMemory storage")
}

const NOW_MILLIS: i64 = 1_000_000_000;

/// Fixed-dimension vector derived from text length. Stands in for a real
/// model pass — the kit owns the pipeline, the host owns this provider.
struct FakeVectorProvider {
    dim: usize,
}

impl EmbeddingProvider for FakeVectorProvider {
    fn model_id(&self) -> &str { "test-fake-vector-v1" }
    fn model_version(&self) -> &str { "1.0.0" }
    fn embed(&self, _text: &str) -> Result<Engram, SynapseKitError> {
        Ok(Engram::ZERO)
    }
    fn embed_float(&self, text: &str) -> Result<Vec<f32>, SynapseKitError> {
        if text.is_empty() { return Ok(vec![]); }
        let base = (text.len() as f32).max(1.0);
        Ok((0..self.dim).map(|d| ((d as f32 + 1.0) / base).sin()).collect())
    }
}

fn make_corpus_pretrained() -> Corpus {
    let config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory);
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(config));
    Corpus::open(
        storage,
        EmbeddingModelConfig::Pretrained { provider: Box::new(FakeVectorProvider { dim: 384 }) },
    )
    .expect("Corpus::open must succeed with Pretrained config")
}

mod round_trip;
mod remove_and_count;
mod providers_and_configuration;
