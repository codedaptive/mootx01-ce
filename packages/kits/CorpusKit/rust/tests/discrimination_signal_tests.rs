// codechi:test rit
//! Tests for `FloatDiscriminationSignal` and `float_nearest_per_signal_with_discrimination`.
//! Saturation-aware discrimination signal, CorpusKit measurement half.
//!
//! Coverage:
//!   §1  Dark outcomes — `float_nearest_per_signal_with_discrimination` yields
//!       `None` discrimination for every non-`Hits` outcome variant.
//!   §2  Saturated fixture — uniform provider → all cosines ≈ 1.0
//!       → `relative_spread` < 0.10 (discount would engage in coordinator).
//!   §3  Contrastive fixture — directional one-hot provider → clear winner
//!       at cosine 1.0, distractors at cosine 0.0 → `relative_spread` ≥ 0.15.
//!   §4  Single-hit outcome → `relative_spread` = 0.0 (max == min).
//!
//! INTELLECTUS LOCK: all tests hold the shared lock (tests/serial): the float
//! reads emit corpus.float_lane.* metrics, and the telemetry tests, which hold
//! the lock exclusively, count them through a capturing sink.

use corpus_kit::{Corpus, EmbeddingModelConfig, FloatLaneOutcome};
use engram_lib::Engram;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage};
use std::sync::Arc;
use synapsekit::{EmbeddingProvider, SynapseKitError};
use uuid::Uuid;

// ── Process-wide lock ────────────────────────────────────────────────────────
//
// Shared with the other test modules of the one `main` test program
// (corpus_tests, corpuskit_telemetry_tests, ...): every one of them takes
// the single lock in `tests/serial/mod.rs`, these tests in its shared mode.

use crate::serial::shared_lock;

// ── Corpus helpers ────────────────────────────────────────────────────────────

const NOW_MS: i64 = 1_700_000_000_000;

fn new_storage() -> Arc<dyn Storage> {
    let config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory);
    Arc::new(InMemoryStorage::new(config))
}

/// One-hot 384-d directional provider: the FNV-1a hash of the text's UTF-8
/// bytes picks the axis, so distinct texts map to orthogonal directions
/// (cosine ≈ 0.0) and identical texts to the same direction (cosine 1.0).
struct DirectionalProvider;
impl EmbeddingProvider for DirectionalProvider {
    fn model_id(&self) -> &str { "test-directional-v1" }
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

/// Uniform provider: every text returns the same direction vector, so every
/// cosine similarity is 1.0.
struct UniformProvider;
impl EmbeddingProvider for UniformProvider {
    fn model_id(&self) -> &str { "test-uniform-v1" }
    fn model_version(&self) -> &str { "1.0.0" }
    fn embed(&self, _text: &str) -> Result<Engram, SynapseKitError> { Ok(Engram::ZERO) }
    fn embed_float(&self, _text: &str) -> Result<Vec<f32>, SynapseKitError> {
        Ok(vec![1.0_f32; 384])
    }
}

fn open_corpus(provider: Box<dyn EmbeddingProvider>) -> Corpus {
    Corpus::open(new_storage(), EmbeddingModelConfig::Pretrained { provider })
        .expect("Corpus::open must succeed with a host provider")
}

// ── §1: Dark outcomes → None discrimination ───────────────────────────────────

/// Empty query (limit = 0) → EmptyQuery outcome → discrimination is None.
#[test]
fn dark_empty_query_yields_none_discrimination() {
    let _guard = shared_lock();

    let corpus = open_corpus(Box::new(DirectionalProvider));
    corpus.ingest("some content here", "doc1", NOW_MS).unwrap();

    let results = corpus.float_nearest_per_signal_with_discrimination("some content", 0);
    let (_, outcome, disc) = results.into_iter().next().expect("at least one slot");
    assert!(
        matches!(outcome, FloatLaneOutcome::EmptyQuery),
        "limit=0 must yield EmptyQuery; got {outcome:?}"
    );
    assert!(
        disc.is_none(),
        "EmptyQuery must yield None discrimination; got {disc:?}"
    );
}

/// No ingest on a float-capable corpus → UnavailableNoFloatRows → discrimination is None.
#[test]
fn dark_no_float_rows_yields_none_discrimination() {
    let _guard = shared_lock();

    // The provider CAN embed float, but no rows are stored → NoFloatRows.
    let corpus = open_corpus(Box::new(UniformProvider));
    let results = corpus.float_nearest_per_signal_with_discrimination("any query", 5);
    let (_, outcome, disc) = results.into_iter().next().expect("at least one slot");
    assert!(
        matches!(outcome, FloatLaneOutcome::UnavailableNoFloatRows),
        "empty corpus must yield UnavailableNoFloatRows; got {outcome:?}"
    );
    assert!(
        disc.is_none(),
        "UnavailableNoFloatRows must yield None discrimination; got {disc:?}"
    );
}

/// INTERFACE:3619-3621; Swift DiscriminationSignalTests.nilForProviderOptOut.
#[test]
fn nil_for_provider_opt_out() {
    let _guard = shared_lock();
    let corpus = Corpus::open_with_provider(new_storage(), Box::new(corpus_kit_providers::RandomIndexingProvider::new())).unwrap();
    let (_, outcome, discrimination) = corpus.float_nearest_per_signal_with_discrimination("car engine", 5)
        .into_iter().next().unwrap();
    assert!(matches!(outcome, FloatLaneOutcome::UnavailableProviderOptOut), "{outcome:?}");
    assert_eq!(discrimination, None);
}

/// INTERFACE:3619-3621; Swift DiscriminationSignalTests.nilForStoreError.
#[test]
fn nil_for_store_error() {
    let _guard = shared_lock();
    let corpus = open_corpus(Box::new(UniformProvider));
    *corpus.forced_float_error.lock().unwrap() = Some("injected failure".into());
    let (_, outcome, discrimination) = corpus.float_nearest_per_signal_with_discrimination("query", 5)
        .into_iter().next().unwrap();
    assert!(matches!(outcome, FloatLaneOutcome::StoreError(_)), "{outcome:?}");
    assert_eq!(discrimination, None);
}

/// INTERFACE:3619-3621; Swift DiscriminationSignalSaturatedHelper.nonPositiveMaxCosine.
#[test]
fn non_positive_max_cosine() {
    struct OppositeProvider;
    impl EmbeddingProvider for OppositeProvider {
        fn model_id(&self) -> &str { "test-opposite-v1" }
        fn model_version(&self) -> &str { "1.0.0" }
        fn embed(&self, _: &str) -> Result<Engram, SynapseKitError> { Ok(Engram::ZERO) }
        fn embed_float(&self, text: &str) -> Result<Vec<f32>, SynapseKitError> {
            let mut vector = vec![0.0; 384];
            vector[0] = if text == "query" { 1.0 } else { -1.0 };
            Ok(vector)
        }
    }
    let _guard = shared_lock();
    let corpus = open_corpus(Box::new(OppositeProvider));
    corpus.ingest("first document", "doc-1", NOW_MS).unwrap();
    corpus.ingest("second document", "doc-2", NOW_MS).unwrap();
    let (_, outcome, discrimination) = corpus.float_nearest_per_signal_with_discrimination("query", 5)
        .into_iter().next().unwrap();
    match outcome {
        FloatLaneOutcome::Hits(hits) => {
            assert_eq!(hits.len(), 2);
            assert!(hits.iter().all(|(_, cosine)| *cosine <= 0.0), "{hits:?}");
        }
        other => panic!("expected non-positive hits, got {other:?}"),
    }
    assert_eq!(discrimination.unwrap().relative_spread, 0.0);
}

// ── §2: Saturated fixture ─────────────────────────────────────────────────────

/// Uniform model: all docs return the same direction vector → all cosines 1.0
/// → relative_spread = (1.0 - 1.0) / 1.0 = 0.0 < 0.10 (saturated regime).
#[test]
fn saturated_fixture_yields_low_spread() {
    let _guard = shared_lock();

    let corpus = open_corpus(Box::new(UniformProvider));
    corpus.ingest("document one text",   "d1", NOW_MS).unwrap();
    corpus.ingest("document two text",   "d2", NOW_MS).unwrap();
    corpus.ingest("document three text", "d3", NOW_MS).unwrap();
    corpus.ingest("document four text",  "d4", NOW_MS).unwrap();

    let results = corpus.float_nearest_per_signal_with_discrimination("any query text", 4);
    let (_, outcome, disc) = results.into_iter().next().expect("at least one slot");

    assert!(
        matches!(outcome, FloatLaneOutcome::Hits(_)),
        "uniform corpus with ingest must yield Hits; got {outcome:?}"
    );
    let signal = disc.expect("saturated fixture must yield Some(FloatDiscriminationSignal)");
    assert!(
        signal.relative_spread < 0.10,
        "saturated fixture must produce spread < 0.10; got {}",
        signal.relative_spread
    );
}

// ── §3: Contrastive fixture ───────────────────────────────────────────────────

/// Directional model: query text == winner text → cosine 1.0 for winner.
/// Distractor texts differ → orthogonal one-hot slots → cosine 0.0.
/// Spread = (1.0 - 0.0) / 1.0 = 1.0 ≥ 0.15 (contrastive regime, no discount).
#[test]
fn contrastive_fixture_yields_high_spread() {
    let _guard = shared_lock();

    let corpus = open_corpus(Box::new(DirectionalProvider));
    corpus.ingest("alpha alpha alpha", "winner",      NOW_MS).unwrap();
    corpus.ingest("omega omega omega", "distractor1", NOW_MS).unwrap();
    corpus.ingest("delta delta delta", "distractor2", NOW_MS).unwrap();
    corpus.ingest("sigma sigma sigma", "distractor3", NOW_MS).unwrap();

    // Query text identical to winner → same token sum → cosine 1.0 for winner.
    let results =
        corpus.float_nearest_per_signal_with_discrimination("alpha alpha alpha", 4);
    let (_, outcome, disc) = results.into_iter().next().expect("at least one slot");

    assert!(
        matches!(outcome, FloatLaneOutcome::Hits(_)),
        "directional corpus with ingest must yield Hits; got {outcome:?}"
    );
    let signal = disc.expect("contrastive fixture must yield Some(FloatDiscriminationSignal)");
    assert!(
        signal.relative_spread >= 0.15,
        "contrastive fixture must produce spread ≥ 0.15; got {}",
        signal.relative_spread
    );
}

// ── §4: Single-hit outcome ────────────────────────────────────────────────────

/// With `limit = 1`, the Hits list contains exactly one entry: max == min →
/// relative_spread = 0.0.
#[test]
fn single_hit_yields_zero_spread() {
    let _guard = shared_lock();

    let corpus = open_corpus(Box::new(DirectionalProvider));
    corpus.ingest("alpha alpha alpha", "doc1", NOW_MS).unwrap();
    corpus.ingest("omega omega omega", "doc2", NOW_MS).unwrap();

    // Request exactly 1 result → single-element Hits list.
    let results =
        corpus.float_nearest_per_signal_with_discrimination("alpha alpha alpha", 1);
    let (_, outcome, disc) = results.into_iter().next().expect("at least one slot");

    match outcome {
        FloatLaneOutcome::Hits(ref hits) => {
            assert_eq!(hits.len(), 1, "limit=1 must yield exactly 1 hit");
        }
        _ => panic!("expected Hits for single-hit test; got {outcome:?}"),
    }

    let signal = disc.expect("single-hit must yield Some(FloatDiscriminationSignal)");
    assert_eq!(
        signal.relative_spread, 0.0,
        "single hit: max == min, spread must be 0.0; got {}",
        signal.relative_spread
    );
    assert_eq!(signal.hit_count, 1);
}
