// Sub-span scoring tests, one subject per child module (declared at the end of this file).
// Past 150 lines: the header and the setup sub_span_scoring_tests's child test modules share; one file keeps the helpers they share.
//! Tests for `sub_span_scoring` — transient sub-span max-cosine scoring.
//!
//! Coverage:
//!   §1  `sub_span_ranges` — deterministic segmentation unit tests.
//!         Verifies UTF-8 byte-offset calculation, window/stride arithmetic,
//!         and overlap stitching. Cross-port contract: must produce bit-identical
//!         ranges as Swift `subSpanRanges` for the same inputs.
//!   §2  `cosine_similarity` — inline L2-normalized dot product unit tests.
//!         Covers identical, orthogonal, opposite, and zero vectors.
//!   §3  `score()` — empty-input fast-path guard.
//!         Empty query or empty candidateIDs → empty map without hitting the
//!         source or provider.
//!   §4  `score()` — provider without a float lane (embed_float returns Err).
//!         Verifies silent degradation: empty map returned, no panic.
//!   §5  Sub-span rescue fixture (the 1.0.x scenario).
//!         A saturated corpus where whole-doc cosine fails to separate but
//!         sub-span max-cosine ranks the true answer first. Uses
//!         `FirstTokenRoutingProvider` and `MapContentSource`.
//!   §6a `CorpusContentEngine::score_sub_spans` delegation.
//!         Verifies the engine wires source + provider and returns scored results.
//!   §6b `Corpus::score_sub_spans` — chunk-based path.
//!         Verifies the corpus path produces non-empty results.
//!   §7  `SubSpanBudget` — the work bound.
//!         The aggregate window budget stops the walk in the
//!         caller's order and names the unscored candidates; the per-record
//!         byte cap cuts on a scalar boundary; the defaults are the
//!         documented bound.

use corpus_kit::{
    content_digest, sub_span_scoring, SubSpanBudget, CorpusContentChangeBatch, CorpusContentConfiguration,
    CorpusContentEngine, CorpusContentId, CorpusContentRecord, CorpusContentSource,
    CorpusContentStore, CorpusDocumentStore, CorpusKitError, CorpusIndexUnitPolicy, CorpusOperatingMode,
    EmbeddingModelConfig,
};
use corpus_kit::Corpus;
use engram_lib::Engram;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage};
use std::collections::HashMap;
use std::sync::Arc;
use uuid::Uuid;
use synapsekit::{EmbeddingProvider, SynapseKitError};
use crate::serial::shared_lock;

// ── Mock content source ───────────────────────────────────────────────────────

/// In-memory `CorpusContentSource` backed by a `HashMap`.
///
/// Implements only the minimum surface needed for `sub_span_scoring::score()`.
/// Does NOT override `records_for()` — exercises the N-serial default
/// implementation that GLK's LocusKit-backed adapter also relies on.
struct MapContentSource {
    records: HashMap<String, CorpusContentRecord>,
}

impl MapContentSource {
    fn new(pairs: Vec<(&str, &str)>) -> Self {
        let records = pairs
            .into_iter()
            .map(|(id, text)| {
                (
                    id.to_string(),
                    CorpusContentRecord {
                        id: id.to_string(),
                        revision: 1,
                        digest: content_digest(text),
                        text: text.to_string(),
                        filed_at_millis: 1_000,
                        dense_composition_text: None,
                        ssc_facts: None, // supplied by GLK layer (schema 19)
                    },
                )
            })
            .collect();
        Self { records }
    }

    fn with_record(mut self, record: CorpusContentRecord) -> Self {
        self.records.insert(record.id.clone(), record);
        self
    }
}

impl CorpusContentSource for MapContentSource {
    fn record(&self, id: &str) -> Result<Option<CorpusContentRecord>, CorpusKitError> {
        Ok(self.records.get(id).cloned())
    }

    fn changes(
        &self,
        _cursor: Option<&str>,
        _limit: usize,
    ) -> Result<CorpusContentChangeBatch, CorpusKitError> {
        Ok(CorpusContentChangeBatch::empty())
    }

    fn active_content_ids(&self) -> Result<Vec<CorpusContentId>, CorpusKitError> {
        let mut ids: Vec<String> = self.records.keys().cloned().collect();
        ids.sort();
        Ok(ids)
    }
}

// ── §7: SubSpanBudget — the work bound ───────────────────────────────────────

use std::sync::atomic::{AtomicUsize, Ordering};

/// Routes like `FirstTokenRoutingProvider` and counts every `embed_float`
/// call, the inference-call meter the budget bounds.
struct CountingRoutingProvider {
    calls: AtomicUsize,
}

impl CountingRoutingProvider {
    fn new() -> Self {
        Self { calls: AtomicUsize::new(0) }
    }
    fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

impl EmbeddingProvider for CountingRoutingProvider {
    fn model_id(&self) -> &str {
        "test-counting-routing-v1"
    }
    fn model_version(&self) -> &str {
        "1.0.0"
    }
    fn embed(&self, _text: &str) -> Result<Engram, SynapseKitError> {
        Err(SynapseKitError::EmbeddingFailed("not used".into()))
    }
    fn embed_float(&self, text: &str) -> Result<Vec<f32>, SynapseKitError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        if text.starts_with("target") {
            Ok(vec![1.0, 0.0])
        } else {
            Ok(vec![0.0, 1.0])
        }
    }
}

/// Eight tokens: two windows at window 4 / overlap 0.
const EIGHT_TOKENS: &str = "target a b c d e f g";

const NOW_MS: i64 = 1_700_000_000_000;

fn in_memory_storage() -> Arc<dyn Storage> {
    let config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory);
    Arc::new(InMemoryStorage::new(config))
}

fn make_engine(
    provider: Box<dyn EmbeddingProvider + Send + Sync>,
) -> (CorpusContentEngine, Arc<CorpusDocumentStore>) {
    let storage = in_memory_storage();
    let config =
        CorpusContentConfiguration::new(CorpusOperatingMode::Standalone, CorpusIndexUnitPolicy::WholeContent)
            .unwrap();
    crate::common::schema_store::migrate_standalone_profile(storage.as_ref(), false);
    let store = Arc::new(CorpusDocumentStore::new(Arc::clone(&storage)));
    let engine = CorpusContentEngine::open(
        Arc::clone(&storage),
        config,
        Arc::clone(&store) as Arc<dyn CorpusContentSource>,
        vec![EmbeddingModelConfig::Pretrained { provider }],
    )
    .expect("open engine");
    (engine, store)
}

/// One-hot 384-d directional provider: Unicode-scalar sum maps each text to
/// a distinct direction.
struct DirectionalProvider;

impl EmbeddingProvider for DirectionalProvider {
    fn model_id(&self) -> &str { "test-directional-v1" }
    fn model_version(&self) -> &str { "1.0.0" }
    fn embed(&self, _text: &str) -> Result<Engram, SynapseKitError> {
        // The Hamming lane uses the binary engram; return zero (no discrimination)
        // so only the float lane's one-hot cosine drives sub-span scoring.
        Ok(Engram::ZERO)
    }
    fn embed_float(&self, text: &str) -> Result<Vec<f32>, SynapseKitError> {
        if text.is_empty() { return Ok(vec![]); }
        let mut v = vec![0.0_f32; 384];
        let sum = text.chars().fold(0i32, |a, c| a.wrapping_add(c as i32));
        let slot = ((sum % 384 + 384) % 384) as usize;
        v[slot] = 1.0;
        Ok(v)
    }
}

fn extract_span(text: &str, (start, length): (usize, usize)) -> String {
    let bytes = text.as_bytes();
    std::str::from_utf8(&bytes[start..start + length])
        .unwrap()
        .to_string()
}

/// Routes `embed_float` by text prefix.
///
/// "target…" → vec_A = [1.0, 0.0] (the "query direction").
/// Anything else → vec_B = [0.0, 1.0] (orthogonal).
///
/// Cosine(vec_A, vec_A) = 1.0 → normalized (1+1)/2 = 1.0.
/// Cosine(vec_A, vec_B) = 0.0 → normalized (0+1)/2 = 0.5.
struct FirstTokenRoutingProvider;

impl EmbeddingProvider for FirstTokenRoutingProvider {
    fn model_id(&self) -> &str {
        "test-first-token-routing-v1"
    }

    fn model_version(&self) -> &str {
        "1.0.0"
    }

    fn embed(&self, _text: &str) -> Result<Engram, SynapseKitError> {
        // Not called by sub_span_scoring::score — stub satisfies trait.
        Err(SynapseKitError::EmbeddingFailed(
            "FirstTokenRoutingProvider: embed() not needed for sub-span tests".into(),
        ))
    }

    fn embed_float(&self, text: &str) -> Result<Vec<f32>, SynapseKitError> {
        if text.is_empty() {
            return Ok(vec![]);
        }
        // Route: texts starting with "target" → vec_A, others → vec_B.
        if text.starts_with("target") {
            Ok(vec![1.0, 0.0])
        } else {
            Ok(vec![0.0, 1.0])
        }
    }
}

/// Float-lane opt-out: `embed_float` uses the default throwing implementation.
/// Used in §4 to verify that `score()` returns an empty map on opt-out.
struct ThrowingFloatProvider;

impl EmbeddingProvider for ThrowingFloatProvider {
    fn model_id(&self) -> &str {
        "test-throwing-float-v1"
    }

    fn model_version(&self) -> &str {
        "1.0.0"
    }

    fn embed(&self, _text: &str) -> Result<Engram, SynapseKitError> {
        Err(SynapseKitError::EmbeddingFailed(
            "ThrowingFloatProvider: embed() not used".into(),
        ))
    }

    // embed_float falls back to the default opt-out impl which returns Err.
}

mod ranges;
mod cosine;
mod score;
mod engine_and_corpus;
mod budget;
