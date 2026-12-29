// Recall tombstone filter tests, one subject per child module (declared at the end of this file).
// Past 150 lines: the header and the setup recall_tombstone_filter_tests's child test modules share; one file keeps the helpers they share.
//! Recall tombstone filter (ruling R-71).
//!
//! A removed content id must never come back from recall, the BM25 lane, or
//! the float lane, even when a foreign consumer keeps the vector rows of that
//! id alive by claiming their representation family. The vector rows of a
//! shared family are retained by removal (ruling point 1); the tombstone's
//! shared-rows bit (bit 16) marks the rows the release sweep still owes
//! (ruling point 3); the filter keeps tombstones out of every lane (ruling
//! point 2).

use corpus_kit::{
    CorpusContentConfiguration, CorpusContentEngine, CorpusContentSource, CorpusDocumentStore,
    CorpusIndexState, CorpusIndexStateStore, CorpusIndexUnitPolicy, CorpusOperatingMode,
    EmbeddingModelConfig, FloatLaneOutcome, CLAIMS_CONSUMER,
};
use engram_lib::Engram;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage, TypedValue};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;
use synapsekit::{
    EmbeddingProvider, FloatMetric, SynapseKitError, VectorRepresentationClaims,
    VectorRepresentationKey,
};
use uuid::Uuid;
use crate::serial::shared_lock;

const NOW: i64 = 1_700_000_000_000;
/// The instant every fixture removal is stamped with. Distinct from `NOW`, the
/// ingest instant, so a removal that stamps any other clock cannot pass the
/// K-379 clock gate by coincidence.
const REMOVE_AT: i64 = NOW + 3_600_123;
const _: () = assert!(REMOVE_AT != NOW, "removal clock must differ from ingest clock");

const FIXTURE_VERSION: &str = "1.0.0";
const SIGNAL_A: &str = "tombstone-fixture-a";
const SIGNAL_B: &str = "tombstone-fixture-b";
const SIGNALS: [&str; 2] = [SIGNAL_A, SIGNAL_B];
const LANES: [u32; 2] = [0, 1];
const FOREIGN: &str = "foreign-consumer";

/// Deterministic float-capable provider. Same text gives the same engram and
/// the same float vector on every run; different texts give different vectors.
struct FixtureProvider {
    model: &'static str,
}

/// FNV-1a over the bytes of `text`, salted so that different salts give
/// independent words. Used to derive engram words and float components.
fn text_hash(text: &str, salt: u64) -> u64 {
    text.bytes().fold(14_695_981_039_346_656_037u64 ^ salt, |acc, b| {
        (acc ^ b as u64).wrapping_mul(1_099_511_628_211)
    })
}

impl EmbeddingProvider for FixtureProvider {
    fn model_id(&self) -> &str {
        self.model
    }

    fn model_version(&self) -> &str {
        FIXTURE_VERSION
    }

    fn embed(&self, text: &str) -> Result<Engram, SynapseKitError> {
        Ok(Engram::new(
            text_hash(text, 1),
            text_hash(text, 2),
            text_hash(text, 3),
            text_hash(text, 4),
        ))
    }

    fn embed_float(&self, text: &str) -> Result<Vec<f32>, SynapseKitError> {
        // Components in [0.1, 1.1): strictly positive, so every cosine
        // similarity is finite and no stored row is degenerate.
        Ok((0..8u64)
            .map(|i| (text_hash(text, 10 + i) & 0xFF) as f32 / 255.0 + 0.1)
            .collect())
    }
}

/// Standalone engine over the two fixture signals. The content schema is
/// migrated and nothing is ingested.
fn open_engine() -> (CorpusContentEngine, Arc<dyn Storage>) {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::InMemory,
    )));
    crate::common::schema_store::migrate_standalone_profile(storage.as_ref(), false);
    let config = CorpusContentConfiguration::new(
        CorpusOperatingMode::Standalone,
        CorpusIndexUnitPolicy::WholeContent,
    )
    .expect("configuration");
    let source = Arc::new(CorpusDocumentStore::new(Arc::clone(&storage)))
        as Arc<dyn CorpusContentSource>;
    let engine = CorpusContentEngine::open(
        Arc::clone(&storage),
        config,
        source,
        vec![
            EmbeddingModelConfig::Pretrained {
                provider: Box::new(FixtureProvider { model: SIGNAL_A }),
            },
            EmbeddingModelConfig::Pretrained {
                provider: Box::new(FixtureProvider { model: SIGNAL_B }),
            },
        ],
    )
    .expect("open engine");
    (engine, storage)
}

fn key(model: &str, lane: u32) -> VectorRepresentationKey {
    VectorRepresentationKey::new(model, FIXTURE_VERSION, lane)
}

/// The engine registers its own claims (reconcile), then the foreign
/// consumer claims both lanes of both signals. The engine's own claim must
/// be in place first, so the removal sees the families as shared.
fn claim_as_foreign(engine: &CorpusContentEngine, storage: &Arc<dyn Storage>) {
    engine
        .reconcile_configured_providers(NOW)
        .expect("reconcile engine claims");
    let claims = VectorRepresentationClaims::new(Arc::clone(storage));
    for model in SIGNALS {
        for lane in LANES {
            let held = claims
                .claimants(&key(model, lane))
                .expect("read claimants");
            assert!(
                held.iter().any(|c| c == CLAIMS_CONSUMER),
                "precondition: engine did not claim {model} lane {lane}"
            );
        }
    }
    for model in SIGNALS {
        for lane in LANES {
            claims
                .register_claim(FOREIGN, &key(model, lane), NOW)
                .expect("register foreign claim");
        }
    }
}

/// Item ids holding a vectors row under `model` at `lane`.
fn vector_items(storage: &Arc<dyn Storage>, model: &str, lane: u32) -> BTreeSet<String> {
    storage
        .row_store()
        .query("vectors", None, &[], None, None)
        .expect("query vectors")
        .iter()
        .filter(|row| matches!(row.get("model_id"), Some(TypedValue::Text(m)) if m == model))
        .filter(|row| {
            matches!(row.get("vector_index"), Some(TypedValue::Int(i)) if *i == i64::from(lane))
        })
        .filter_map(|row| match row.get("item_id") {
            Some(TypedValue::Text(id)) => Some(id.clone()),
            _ => None,
        })
        .collect()
}

/// The checkpoint row of `id`, tombstones included.
fn state_of(storage: &Arc<dyn Storage>, id: &str) -> Option<CorpusIndexState> {
    CorpusIndexStateStore::new(Arc::clone(storage))
        .state(id)
        .expect("read index state")
}

/// Shared fixture: `a`, `b`, `c` indexed. With `foreign` set, the foreign
/// consumer holds both lanes of both signals before `a` is removed; without
/// it, `a` is removed under no foreign claim.
fn tombstoned_fixture(foreign: bool) -> (CorpusContentEngine, Arc<dyn Storage>) {
    let (engine, storage) = open_engine();
    for (id, text) in [
        ("a", "quick brown fox jumps"),
        ("b", "quick brown fox sleeps"),
        ("c", "slow green turtle"),
    ] {
        engine.ingest(text, id, NOW).expect("ingest");
    }
    if foreign {
        claim_as_foreign(&engine, &storage);
    } else {
        engine
            .reconcile_configured_providers(NOW)
            .expect("reconcile engine claims");
    }
    engine.remove_content("a", REMOVE_AT).expect("remove a");
    (engine, storage)
}

const QUERY: &str = "quick brown fox";

fn recall_ids(engine: &CorpusContentEngine, query: &str, limit: usize) -> Vec<String> {
    engine
        .recall(query, limit)
        .expect("recall")
        .into_iter()
        .map(|hit| hit.id)
        .collect()
}

fn has(ids: &[String], id: &str) -> bool {
    ids.iter().any(|candidate| candidate == id)
}

/// The content ids of one signal's outcome. Panics on any outcome that is
/// not `Hits`, so a dark lane cannot satisfy a "no tombstone" assertion.
fn hit_ids(signal: &str, outcome: &FloatLaneOutcome) -> Vec<String> {
    match outcome {
        FloatLaneOutcome::Hits(hits) => hits.iter().map(|(id, _)| id.clone()).collect(),
        other => panic!("signal {signal}: expected Hits, got {other:?}"),
    }
}

/// Limit-honesty fixture: `removed_count` removed ids whose text is the query
/// itself, so they are the nearest vectors in both lanes, and one live id whose
/// text shares no term with the query. The keyword lane must not lift the live
/// id above the removed ids; only the vector lane's refill can.
fn crowd_fixture(removed_count: usize) -> (CorpusContentEngine, Arc<dyn Storage>) {
    let (engine, storage) = open_engine();
    for i in 0..removed_count {
        engine
            .ingest("quick brown fox", &format!("r{i:02}"), NOW)
            .expect("ingest crowd");
    }
    engine
        .ingest("slow green turtle", "live", NOW)
        .expect("ingest live");
    claim_as_foreign(&engine, &storage);
    for i in 0..removed_count {
        engine
            .remove_content(&format!("r{i:02}"), REMOVE_AT)
            .expect("remove crowd");
    }
    (engine, storage)
}

/// Bit 16 of `corpus_index_state.operational_bitmap` (`shared_rows_retained`,
/// docs/BITMAP_LAYOUT.md growth range). Set only together with the removed
/// bit, by the remove path, when a family this engine writes was skipped
/// because another consumer claims it. Read as a raw bit here.
const SHARED_ROWS_RETAINED_BIT: i64 = 1 << 16;

/// The foreign consumer releases every claim it holds.
fn release_foreign(storage: &Arc<dyn Storage>) {
    let claims = VectorRepresentationClaims::new(Arc::clone(storage));
    for model in SIGNALS {
        for lane in LANES {
            claims
                .release_claim(FOREIGN, &key(model, lane))
                .expect("release foreign claim");
        }
    }
}

/// Count of vectors rows keyed to `item`, across every model and lane.
fn vector_rows_for_item(storage: &Arc<dyn Storage>, item: &str) -> usize {
    storage
        .row_store()
        .query("vectors", None, &[], None, None)
        .expect("query vectors")
        .iter()
        .filter(|row| matches!(row.get("item_id"), Some(TypedValue::Text(id)) if id == item))
        .count()
}

/// Ids of the tombstones the release sweep still owes (removed and bit 16).
fn shared_rows_retained_ids(storage: &Arc<dyn Storage>) -> Vec<String> {
    CorpusIndexStateStore::new(Arc::clone(storage))
        .shared_rows_retained_content_ids()
        .expect("read shared-rows-retained ids")
}

mod recall_filters;
mod shared_rows_bit;
mod removed_ids_and_clock;
