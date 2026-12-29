// Counts blob sentinel tests, one subject per child module (declared at the end of this file).
//! corpus_counts_blob_sentinel_tests — regression coverage for the
//! migration counts blob sentinel contract.
//!
//! The upgrade migration (`corpus_counts_migration_core` in upgrade.rs) writes
//! an empty blob (`TypedValue::Blob(vec![])`) into `corpus_provider_counts.counts`
//! for every row while preserving the monotone anchors (`doc_count` / `vocab_size`).
//! `restore_counts_into` intercepts that empty blob, the `INVALIDATED_COUNTS_SENTINEL`,
//! before any provider is called. A provider's `BasisReader::expect_magic` would reject
//! an empty slice with `DecodingFailure`, so the sentinel check must come first.
//! It returns `Ok(false)`: "nothing stored, start from zero".
//!
//! Suite:
//!   T1 — sentinel recovery, no v4 term rows, no v3 vocab rows
//!   T2 — sentinel recovery with surviving v4 term rows (the migration leaves them)
//!   T3 — no-weakening guard: a valid non-empty blob still restores (returns Ok(true))
//!   T4 — non-empty but undecodable blob still propagates DecodingFailure (the loud
//!         failure is intentional: silence would hide genuine corruption)
//!
//! All tests use InMemory storage: the sentinel path requires no migration ladder,
//! only the row shapes the upgrade produces.

use corpus_kit::corpus_provider_counts_store::{
    CorpusProviderCountsStore, INVALIDATED_COUNTS_SENTINEL, is_invalidated_counts,
};
use corpus_kit::CorpusKitError;
use corpus_kit_providers::RandomIndexingProvider;
use corpus_kit::TrainableEmbeddingBasis;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::storage::{BackendConfiguration, EstateConfiguration, Storage};
use persistence_kit::types::TypedValue;
use std::collections::BTreeMap;
use std::sync::Arc;
use uuid::Uuid;

// ─── Epoch constant ──────────────────────────────────────────────────────────

/// Epoch-milliseconds for counts rows. Never SystemTime::now() (determinism mandate).
const NOW_MILLIS: i64 = 1_755_500_000_000;

// ─── Storage helper ──────────────────────────────────────────────────────────

/// Open an InMemory storage instance and initialise it with the v4 CorpusKit
/// counts schema. Sufficient for all sentinel tests — no migration ladder needed.
fn open_in_memory() -> Arc<dyn Storage> {
    let config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory);
    let st: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(config));
    st.migrate(&CorpusProviderCountsStore::schema_declaration())
        .expect("schema migration must succeed on InMemory storage");
    st
}

/// Write a `corpus_provider_counts` row with a valid, non-empty provider blob
/// produced by serialising an untrained `RandomIndexingProvider`. The blob
/// carries a valid magic header + zero-vocabulary state, so `restore_counts`
/// succeeds and returns an empty-but-present provider.
fn seed_valid_counts_row(st: &Arc<dyn Storage>) {
    // An untrained provider serializes a valid magic header + empty vocabulary.
    // The round-trip succeeds: restore_counts accepts it and leaves the provider
    // in the "no accumulated state" configuration, which is distinct from the
    // sentinel: the sentinel means "never had counts, rebuild from zero"; a zero
    // vocabulary means "was trained on an empty corpus".
    let provider = RandomIndexingProvider::new();
    let blob = provider.serialize_counts();
    assert!(
        !blob.is_empty(),
        "serialize_counts must produce a non-empty blob even for an untrained provider"
    );

    let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
    values.insert("model_id".into(), TypedValue::Text("random-indexing-v1".into()));
    values.insert("model_version".into(), TypedValue::Text("1.1.0".into()));
    values.insert("counts".into(), TypedValue::Blob(blob));
    values.insert("doc_count".into(), TypedValue::Int(0));
    values.insert("vocab_size".into(), TypedValue::Int(0));
    values.insert("updated_at".into(), TypedValue::Timestamp(NOW_MILLIS));
    st.row_store()
        .upsert(
            "corpus_provider_counts",
            values,
            &["model_id".into(), "model_version".into()],
        )
        .expect("upsert valid counts row");
}

/// Write a `corpus_provider_counts` row with a non-empty but undecodable blob.
/// `b"not-a-valid-counts-blob"` carries no magic header, so every provider's
/// `BasisReader::expect_magic` rejects it.
fn seed_corrupt_counts_row(st: &Arc<dyn Storage>) {
    let blob = b"not-a-valid-counts-blob".to_vec();
    let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
    values.insert("model_id".into(), TypedValue::Text("random-indexing-v1".into()));
    values.insert("model_version".into(), TypedValue::Text("1.1.0".into()));
    values.insert("counts".into(), TypedValue::Blob(blob));
    values.insert("doc_count".into(), TypedValue::Int(0));
    values.insert("vocab_size".into(), TypedValue::Int(0));
    values.insert("updated_at".into(), TypedValue::Timestamp(NOW_MILLIS));
    st.row_store()
        .upsert(
            "corpus_provider_counts",
            values,
            &["model_id".into(), "model_version".into()],
        )
        .expect("upsert corrupt counts row");
}

/// Write a `corpus_provider_counts` row shaped exactly like a post-migration row:
///   counts = the sentinel (empty blob, `vec![]`)
///   doc_count = `doc_count` (monotone anchor preserved by migration)
///   vocab_size = `vocab_size` (monotone anchor preserved by migration)
///
/// No vocab rows. No v4 term rows (unless the caller writes them separately).
fn seed_sentinel_counts_row(st: &Arc<dyn Storage>, doc_count: i64, vocab_size: i64) {
    let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
    values.insert("model_id".into(), TypedValue::Text("random-indexing-v1".into()));
    values.insert("model_version".into(), TypedValue::Text("1.1.0".into()));
    // The migration sentinel: an empty blob invalidates the opaque provider
    // counts without deleting the row (anchors must be preserved). Using the
    // shared INVALIDATED_COUNTS_SENTINEL constant pins both the migration writer
    // and this test to the same predicate so they cannot drift independently.
    values.insert(
        "counts".into(),
        TypedValue::Blob(INVALIDATED_COUNTS_SENTINEL.to_vec()),
    );
    values.insert("doc_count".into(), TypedValue::Int(doc_count));
    values.insert("vocab_size".into(), TypedValue::Int(vocab_size));
    values.insert("updated_at".into(), TypedValue::Timestamp(NOW_MILLIS));
    st.row_store()
        .upsert(
            "corpus_provider_counts",
            values,
            &["model_id".into(), "model_version".into()],
        )
        .expect("upsert sentinel counts row");
}

mod sentinel_recovery;
mod blob_guards;
