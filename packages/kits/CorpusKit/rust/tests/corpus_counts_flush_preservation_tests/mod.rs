// Counts flush preservation tests, one subject per child module (declared at the end of this file).
// Past 150 lines: the header and the setup corpus_counts_flush_preservation_tests's child test modules share; one file keeps the helpers they share.
//! corpus_counts_flush_preservation_tests — regression coverage for the
//! sentinel-preserving flush guard in `persist_counts_into`.
//!
//! ## What this suite pins
//!
//! After the upgrade migration writes the empty-blob sentinel into
//! `corpus_provider_counts.counts`, the reindex path calls:
//!   1. `persist_counts_into` (flush the in-memory accumulator)
//!   2. `restore_counts_into` (check whether anything is stored)
//!
//! Step 1 runs BEFORE step 2 (see Corpus+reindex.swift:130 /
//! src/corpus/reindex_with_budget.rs:146). At that point the in-memory accumulator
//! is empty — nothing has been trained since the migration. Without the flush
//! guard, step 1 serialises a valid-but-empty accumulator blob over the
//! sentinel, erasing the "rebuild from zero" signal.
//! Step 2 then finds a non-sentinel blob, returns `Ok(true)`, and the caller
//! guard cannot fire — a zero-vocabulary basis is published over the trained basis
//! the migration deliberately preserved.
//!
//! The flush guard prevents this: when the provider's
//! `counts_vocabulary_size() == 0` AND the stored row carries the sentinel, the
//! flush returns `Ok(())` without touching storage.
//!
//! Suite:
//!   FP2 — a non-empty accumulator preserves the sentinel until a full-corpus
//!          retrain can publish a replacement.
//!   FP3 — an empty accumulator leaves the sentinel and the stored doc_count
//!          and vocab_size anchors unchanged after a suppressed flush.
//!
//!   DP1 — decomposing branch: the header lands in the counts row, the term pairs
//!          in the v4 pair (stale v4 rows replaced), the caller's anchors and time
//!          are stored, and `corpus_provider_vocab` is neither accessed nor written.
//!   WB1 — whole-blob branch: the provider's blob lands byte-identical, the stale
//!          v4 rows for the model are cleared, and `corpus_provider_vocab` is
//!          left alone.
//!   DP1/WB1 use committed caller-supplied transactions.
//!   TX1/TX2 roll back the decomposing/whole-blob writes, respectively, preserving
//!          seeded blobs, anchors and payloads with no vocabulary access.
//!
//! All tests use InMemory storage (no migration ladder needed; only the row shapes
//! the upgrade produces).

use corpus_kit::corpus_provider_counts_store::{
    is_invalidated_counts, CorpusProviderCountsStore, INVALIDATED_COUNTS_SENTINEL,
};
use corpus_kit::{CorpusKitError, CorpusKitResult, TrainableEmbeddingBasis};
use corpus_kit_providers::RandomIndexingProvider;
use persistence_kit::error::{StorageError, StorageResult};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::predicate::{OrderClause, StoragePredicate};
use persistence_kit::row_store::RowStore;
use persistence_kit::storage::{
    BackendConfiguration, EstateConfiguration, IsolationLevel, Storage, StorageTransaction,
};
use persistence_kit::types::{RowHandle, StorageRow, TypedValue};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use uuid::Uuid;

// ─── Storage helper ──────────────────────────────────────────────────────────

/// Open an InMemory storage instance and initialise it with the v4 CorpusKit
/// counts schema. Mirrors the `open_in_memory` helper in
/// `corpus_counts_blob_sentinel_tests/mod.rs` so the two suites use identical
/// scaffolding and cannot diverge on the storage setup.
fn open_in_memory() -> Arc<dyn Storage> {
    let config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory);
    let st: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(config));
    st.migrate(&CorpusProviderCountsStore::schema_declaration())
        .expect("schema migration must succeed on InMemory storage");
    st
}

// ─── Vocabulary observation: constants ───────────────────────────────────────
//
// The persist path writes the counts row and the v4 term pair. It must not
// query, write, delete or count the v3 `corpus_provider_vocab` table. Every
// case routes its persist through `RecordingRowStore`, which logs each
// table-addressed call before forwarding it unchanged to the real row store.
// Seeding and verification use the real storage directly, outside the recorded
// window.

/// The v3 term table. The persist path must not touch it.
const VOCAB_TABLE: &str = "corpus_provider_vocab";

/// Model key for the decomposing case (v4 registry integer 0).
const RI_MODEL: &str = "random-indexing-v1";
/// Both persist branches use Swift's target model identity.
const WHOLEBLOB_MODEL: &str = RI_MODEL;
/// Model version for every key in this section.
const MODEL_VERSION: &str = "1.1.0";

/// The authoritative Swift three-document corpus and sorted canonical token set.
const RI_TEXTS: [&str; 3] = [
    "alpha beta gamma delta",
    "beta gamma epsilon",
    "gamma delta zeta eta theta",
];
const RI_TERMS: [&str; 8] = ["alpha", "beta", "delta", "epsilon", "eta", "gamma", "theta", "zeta"];

/// The whole-blob fixture: one complete, fixed, non-empty counts blob that the
/// provider returns from `serialize_counts`.
const WHOLEBLOB_COUNTS: &[u8] = b"\x57\x42\x31\x00\xff\x80\x7f\x01whole-blob-fixture-v1";

const WHOLEBLOB_VOCAB_SIZE: usize = 7;

/// Stale state that a write must replace. The seeded counts blob is not the
/// sentinel, so a non-retrain write runs past the flush guard. The seeded anchors
/// differ from both write sets, so an overwrite is visible.
const STALE_COUNTS: &[u8] = b"legacy-serialized-counts";
const STALE_DOC_COUNT: usize = 7;
const STALE_VOCAB_SIZE: usize = 3;
const STALE_TERM: &str = "stale-term";
const LEGACY_TERM: &str = "legacy-term";
/// Swift's seeded identities: legacy=5, stale=6, shared target=7, shared foreign=8,
/// foreign-only=9. These opaque 8192-byte payloads are not provider serialization.
fn vector(seed: usize) -> Vec<u8> {
    (0..8192).map(|i| ((i + seed) % 251) as u8).collect()
}

/// Cross-port fixed instants, in this store's epoch-milliseconds API.
const PERSIST_MILLIS: i64 = 1_750_000_000_000;
const ROLLBACK_MILLIS: i64 = 1_750_000_060_000;

/// Assert the stored counts row for `model_id` is the seeded stale state, with
/// the seeded v3 and v4 rows still present.
fn assert_stale_state_intact(store: &CorpusProviderCountsStore, model_id: &str, whole_blob: bool) {
    let loaded = store
        .load(model_id, MODEL_VERSION)
        .expect("load counts after rollback")
        .expect("counts row must be present after rollback");
    assert_eq!(loaded.counts, STALE_COUNTS, "counts blob must be the seeded stale blob");
    assert_eq!(loaded.document_count, STALE_DOC_COUNT, "doc anchor must be the seeded value");
    assert_eq!(loaded.vocab_size, STALE_VOCAB_SIZE, "vocab anchor must be the seeded value");
    assert_eq!(loaded.updated_at_millis, PERSIST_MILLIS, "updated_at must be the seeded value");
    let mut payloads = store.load_term_payloads(model_id).expect("load v4 payloads after rollback");
    payloads.sort();
    let mut expected = vec![(STALE_TERM.to_string(), vector(6))];
    if whole_blob {
        expected.push(("shared-term".to_string(), vector(7)));
        assert_foreign_payloads(store);
    }
    expected.sort();
    assert_eq!(payloads, expected, "v4 payloads must be the seeded stale payloads");
    assert_eq!(
        store
            .load_vocab(model_id, MODEL_VERSION)
            .expect("load v3 rows after rollback"),
        vec![(LEGACY_TERM.to_string(), vector(5))],
        "v3 vocab rows must be the seeded rows"
    );
}

/// Caller anchors intentionally need not equal the provider's vocabulary size.
const RI_DOC_COUNT: usize = 3;

const RI_VOCAB_SIZE: usize = 7;

/// One v4 term payload: a u32 element count (`RI_DIMENSION` = 2048) followed by
/// 2048 little-endian f32 values.
const RI_TERM_PAYLOAD_BYTES: usize = 4 + 4 * 2048;

/// Epoch-milliseconds for counts rows. Never SystemTime::now() (determinism mandate).
const NOW_MILLIS: i64 = 1_755_500_000_000;

/// Write a `corpus_provider_counts` row shaped exactly like a post-migration row:
///   counts     = the sentinel (empty blob)
///   doc_count  = `doc_count`  (monotone anchor preserved by migration)
///   vocab_size = `vocab_size` (monotone anchor preserved by migration)
///
/// The constant `INVALIDATED_COUNTS_SENTINEL` ties this seed to the same
/// predicate the guard reads, so any sentinel-format change is a single-site
/// edit and the test tracks it automatically.
fn seed_sentinel_row(st: &Arc<dyn Storage>, doc_count: i64, vocab_size: i64) {
    let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
    values.insert("model_id".into(), TypedValue::Text("random-indexing-v1".into()));
    values.insert("model_version".into(), TypedValue::Text("1.1.0".into()));
    // Empty blob — the migration-invalidation sentinel. Pairs with
    // `is_invalidated_counts` on the read side so neither end can interpret
    // a different shape without both changing.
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

/// Caller anchors for the whole-blob write.
const WHOLEBLOB_DOC_COUNT: usize = 3;

mod fixed_whole_blob_provider;
mod recording_row_store;
mod vocabulary_setup;
use fixed_whole_blob_provider::*;
use recording_row_store::*;
use vocabulary_setup::*;

mod suppressed_flush;
mod decomposing_branch;
mod whole_blob_branch;
mod caller_transactions;
