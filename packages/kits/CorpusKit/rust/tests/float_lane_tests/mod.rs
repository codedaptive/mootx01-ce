// Float lane tests, one subject per child module (declared at the end of this file).
//! Whole-record dense float lane tests of the legacy `Corpus` surface:
//! `FloatLaneOutcome` variants, the forced store-error seam, telemetry
//! parity with monitoring off and on, and the farthest (anti-similar)
//! per-signal recall.

use corpus_kit::{Corpus, EmbeddingModelConfig, FloatLaneOutcome};
use engram_lib::Engram;
use intellectus_lib::Intellectus;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage};
use std::sync::Arc;
use synapsekit::{EmbeddingProvider, SynapseKitError};
use uuid::Uuid;

use crate::serial::{shared_lock, telemetry_lock};

fn make_corpus() -> Corpus {
    let config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory);
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(config));
    Corpus::open(storage, EmbeddingModelConfig::Deterministic)
        .expect("Corpus::open must succeed with InMemory storage")
}

const NOW_MILLIS: i64 = 1_000_000_000;

struct ThrowingFloatProvider;

impl synapsekit::EmbeddingProvider for ThrowingFloatProvider {
    fn model_id(&self) -> &str { "test-throwing-float-v1" }
    fn model_version(&self) -> &str { "1.0.0" }

    fn embed(&self, _text: &str) -> Result<engram_lib::Engram, synapsekit::SynapseKitError> {
        // Return the zero engram — satisfies the contract for empty/non-empty inputs.
        Ok(engram_lib::Engram::ZERO)
    }

    fn embed_float(&self, _text: &str) -> Result<Vec<f32>, synapsekit::SynapseKitError> {
        // Always opt out — this provider has no float lane.
        Err(synapsekit::SynapseKitError::EmbeddingFailed(
            "ThrowingFloatProvider: embed_float is disabled (test-only opt-out)".to_string(),
        ))
    }
}

/// Fake host provider: a fixed-dimension vector derived from the text
/// length. Stands in for a real model pass — the kit owns the pipeline, the
/// host owns the provider.
struct FakeVectorProvider {
    dim: usize,
}

impl EmbeddingProvider for FakeVectorProvider {
    fn model_id(&self) -> &str { "test-fake-vector-v1" }
    fn model_version(&self) -> &str { "1.0.0" }
    fn embed(&self, _text: &str) -> Result<Engram, SynapseKitError> { Ok(Engram::ZERO) }
    fn embed_float(&self, text: &str) -> Result<Vec<f32>, SynapseKitError> {
        let base = (text.split_whitespace().count() as f32).max(1.0);
        Ok((0..self.dim).map(|d| ((d as f32 + 1.0) / base).sin()).collect())
    }
}

fn make_corpus_host_provider() -> Corpus {
    let config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory);
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(config));
    Corpus::open(
        storage,
        EmbeddingModelConfig::Pretrained { provider: Box::new(FakeVectorProvider { dim: 384 }) },
    )
    .expect("Corpus::open must succeed with a host provider")
}

/// A direction-discriminating provider: each text gets a ONE-HOT 384-d
/// direction chosen by the FNV-1a hash of its UTF-8 bytes mod 384, so distinct
/// texts get distinct, mostly-orthogonal directions. Both ports must steer the
/// float lane identically through this provider.
struct DirectionalProvider;

impl EmbeddingProvider for DirectionalProvider {
    fn model_id(&self) -> &str { "test-directional-float-v1" }
    fn model_version(&self) -> &str { "1.0.0" }
    fn embed(&self, _text: &str) -> Result<Engram, SynapseKitError> { Ok(Engram::ZERO) }
    fn embed_float(&self, text: &str) -> Result<Vec<f32>, SynapseKitError> {
        let hash = text.bytes().fold(14_695_981_039_346_656_037u64, |acc, b| {
            (acc ^ u64::from(b)).wrapping_mul(1_099_511_628_211)
        });
        let mut v = vec![0.0_f32; 384];
        v[(hash % 384) as usize] = 1.0;
        Ok(v)
    }
}

fn make_directional_corpus() -> Corpus {
    let config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory);
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(config));
    Corpus::open(
        storage,
        EmbeddingModelConfig::Pretrained { provider: Box::new(DirectionalProvider) },
    )
    .expect("Corpus::open must succeed with a host provider")
}

fn ids_of(outcome: &FloatLaneOutcome) -> Vec<String> {
    match outcome {
        FloatLaneOutcome::Hits(v) => v.iter().map(|(id, _)| id.clone()).collect(),
        _ => vec![],
    }
}

mod outcomes;
mod forced_provider_opt_out;
mod forced_store_error;
mod per_signal;
