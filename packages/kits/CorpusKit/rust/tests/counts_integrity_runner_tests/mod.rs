// Counts integrity runner tests, one subject per child module (declared at the end of this file).
//! counts_integrity_runner_tests — proves the counts-integrity invariants
//! CAN fail.
//!
//! A conformance runner nobody has seen fail is a claim, not a gate. Defects that
//! shipped past a green suite were each a row state a coherence check would have
//! caught, so a runner must demonstrate that
//! it DETECTS the row states those defects produced.
//!
//! Each invariant gets a PAIR:
//!
//!   *_is_caught     builds the violating row state and asserts the check
//!                   returns a violation. Weaken the invariant and this goes red.
//!   *_clean_passes  runs the same check on a coherent store and asserts
//!                   silence. This is the half that catches an invariant
//!                   asserting something trivially true — one that fired on
//!                   everything would satisfy the first and fail this.
//!
//! Violating states are built from ROWS rather than by reverting production
//! code, so these are permanent rather than a one-off experiment.
//!
//! InMemory storage throughout: every invariant is a property of row shapes,
//! not of a backend. Backend agreement is PersistenceKit's conformance rig.

use crate::common;
use common::counts_integrity::{
    assert_integrity, invalidated_counts_has_no_surviving_term_rows,
    reference_rows_have_live_counts_row, term_dictionary_has_no_orphan_model_bits,
    term_payload_matches_dictionary, verify_integrity,
};
use corpus_kit::corpus_provider_counts_store::{
    CorpusProviderCountsStore, INVALIDATED_COUNTS_SENTINEL,
};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::storage::{BackendConfiguration, EstateConfiguration, Storage};
use persistence_kit::types::TypedValue;
use std::collections::BTreeMap;
use std::sync::Arc;
use uuid::Uuid;

/// Epoch-milliseconds for counts rows. Never SystemTime::now() (determinism mandate).
const NOW_MILLIS: i64 = 1_755_500_000_000;

const MODEL_ID: &str = "random-indexing-v1";
const MODEL_VERSION: &str = "1.1.0";

/// Registry integer for `nmf-v1` — a real registry entry, so the bit under test
/// is one the store could actually assign rather than a value it would reject.
const NMF_BIT: i64 = 3;

fn open_in_memory() -> Arc<dyn Storage> {
    let config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory);
    let st: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(config));
    st.migrate(&CorpusProviderCountsStore::schema_declaration())
        .expect("schema migration must succeed on InMemory storage");
    st
}

fn seed_counts_row(st: &Arc<dyn Storage>, counts: Vec<u8>) {
    let mut v: BTreeMap<String, TypedValue> = BTreeMap::new();
    v.insert("model_id".into(), TypedValue::Text(MODEL_ID.into()));
    v.insert("model_version".into(), TypedValue::Text(MODEL_VERSION.into()));
    v.insert("counts".into(), TypedValue::Blob(counts));
    v.insert("doc_count".into(), TypedValue::Int(1));
    v.insert("vocab_size".into(), TypedValue::Int(1));
    v.insert("updated_at".into(), TypedValue::Timestamp(NOW_MILLIS));
    st.row_store()
        .upsert(
            "corpus_provider_counts",
            v,
            &["model_id".into(), "model_version".into()],
        )
        .expect("upsert counts row");
}

fn seed_reference_row(st: &Arc<dyn Storage>, content_id: &str) {
    let mut v: BTreeMap<String, TypedValue> = BTreeMap::new();
    v.insert("model_id".into(), TypedValue::Text(MODEL_ID.into()));
    v.insert("model_version".into(), TypedValue::Text(MODEL_VERSION.into()));
    v.insert("content_id".into(), TypedValue::Text(content_id.into()));
    v.insert("revision".into(), TypedValue::Int(1));
    v.insert("digest".into(), TypedValue::Text("d1".into()));
    v.insert("updated_at".into(), TypedValue::Timestamp(NOW_MILLIS));
    st.row_store()
        .upsert(
            "corpus_provider_count_references",
            v,
            &[
                "model_id".into(),
                "model_version".into(),
                "content_id".into(),
            ],
        )
        .expect("upsert reference row");
}

fn seed_dictionary_row(st: &Arc<dyn Storage>, term_id: i64, term: &str, models: i64) {
    let mut v: BTreeMap<String, TypedValue> = BTreeMap::new();
    v.insert("term_id".into(), TypedValue::Int(term_id));
    v.insert("term".into(), TypedValue::Text(term.into()));
    v.insert("models".into(), TypedValue::Int(models));
    st.row_store()
        .upsert("corpus_provider_term_dictionary", v, &["term_id".into()])
        .expect("upsert dictionary row");
}

fn seed_payload_row(st: &Arc<dyn Storage>, model_id: i64, term_id: i64) {
    let mut v: BTreeMap<String, TypedValue> = BTreeMap::new();
    v.insert("model_id".into(), TypedValue::Int(model_id));
    v.insert("term_id".into(), TypedValue::Int(term_id));
    v.insert("vector".into(), TypedValue::Blob(vec![1u8; 8]));
    st.row_store()
        .upsert(
            "corpus_provider_term_payload",
            v,
            &["model_id".into(), "term_id".into()],
        )
        .expect("upsert payload row");
}

fn seed_vocab_row(st: &Arc<dyn Storage>, term: &str) {
    let mut v: BTreeMap<String, TypedValue> = BTreeMap::new();
    v.insert("model_id".into(), TypedValue::Text(MODEL_ID.into()));
    v.insert("model_version".into(), TypedValue::Text(MODEL_VERSION.into()));
    v.insert("term".into(), TypedValue::Text(term.into()));
    v.insert("vector".into(), TypedValue::Blob(vec![7u8; 8]));
    st.row_store()
        .upsert(
            "corpus_provider_vocab",
            v,
            &["model_id".into(), "model_version".into(), "term".into()],
        )
        .expect("upsert vocab row");
}

mod references_and_bits;
mod sentinel_and_whole_set;
