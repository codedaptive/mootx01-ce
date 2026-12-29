//! `Corpus`: the unified RAG entry point for corpus-kit.
//!
//! Composes `BundleStore`, `InvertedIndexStore` (BM25 keyword recall),
//! `VectorStore` and an `EmbeddingProvider`. No SynapseKit type appears in
//! the public API; callers see documents and queries only.
//!
//! Concurrency: `InvertedIndexStore`, `VectorStore` and `BundleStore` all
//! write through the one `Arc<dyn Storage>`, which serializes its writers;
//! each guards its own cached state. The struct is `Send + Sync`.

use crate::basis_store::{BasisStore, PersistedBasis};
use crate::corpus_provider_counts_store::CorpusProviderCountsStore;
use crate::removed_source_store::RemovedSourceStore;
use crate::erasure_store::CorpusErasureStore;
use crate::bundle_store::BundleStore;
use crate::engine::inverted_index_store::InvertedIndexStore;
use crate::chunk::{Chunk, ScoredChunk};
use crate::chunker::{split_chunks_with_frontier, ChunkerConfiguration};
use crate::sync_engine_state_store::CorpusSyncEngineStateStore;
use crate::estate_clock::EstateClocks;
use crate::content_engine::DrainClock;
use crate::corpus_ingest_queue::{IngestQueueState, OnEncoded};
#[cfg(any(test, feature = "test-seams"))]
use crate::corpus_ingest_queue::IngestFailureHook;
use crate::error::{CorpusKitError, CorpusKitResult};
use crate::hybrid_recall::{recall as hybrid_recall, HybridRecallConfiguration};
use crate::tokenizer::default_keyword_tokens;
use crate::trainable_embedding_basis::{RetrainingBudget, RetrainingOutcome, RetrainingSkipReason, TrainableEmbeddingBasis};
use substrate_types::merkle_root::MerkleRoot;
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};
use synapsekit::simhash_embedding_provider::FloatSimHashEmbeddingProvider;
use synapsekit::vector_store::{VectorPayloadInput, VectorStore};
use synapsekit::EmbeddingProvider;
use synapsekit::SynapseKitError;
use synapsekit::VectorPayload;
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// Substrate primitives (SimHash, Hamming distance, OR-reduce, HLC tick,
// Bradley-Terry, NMF, FFT, ...) are conformance-gated, byte-identical
// implementations in substrate-types, substrate-kernel and substrate-ml.
// Call them; never copy them inline. The full list is in
// docs/engineering/HARNESS_REFERENCE.md.
// ─────────────────────────────────────────────────────────────────
use persistence_kit::{with_transaction, IsolationLevel, Storage};

/// The whole-record dense float query surface (nearest and farthest per
/// signal, the discrimination signal) and its outcome types. Compiled
/// unconditionally.
pub mod float_lane;
pub use float_lane::{FloatDiscriminationSignal, FloatLaneOutcome};
pub(crate) use float_lane::discrimination_signal_from_outcome;

/// `Corpus::with_drain_clock`. Lives in `corpus/with_drain_clock.rs`.
mod with_drain_clock;
mod with_claim_gate;

// One public item per file in `corpus/`; a private helper used only by that item stays in
// its file, a shared-constants file is named for its constants, and an impl block has its own file.
mod commit_chunk_sizes;
mod corpus_declarations;
use corpus_declarations::corpus_declarations;

pub(crate) mod corpus_upgrade_declarations;

use crate::open_current_schemas::{former_ids, open_current_schemas};
mod corpus_path_reason;
mod corpus_retraining_progress;
mod corpus_retraining_report;
mod corpus_struct;
mod counts_state;
mod embedding_model_config;
mod embedding_model_config_impl;
mod encode_speed;
mod make_deterministic_provider;
mod provider_handle;
mod provider_handle_impl;
mod provider_slot;
mod retraining_phase;
mod retraining_phase_impl;
mod training_path_decision;
pub use corpus_path_reason::CorpusPathReason;
pub use corpus_retraining_progress::CorpusRetrainingProgress;
pub use corpus_retraining_report::CorpusRetrainingReport;
pub use corpus_struct::Corpus;
pub use embedding_model_config::EmbeddingModelConfig;
pub use encode_speed::EncodeSpeed;
pub use retraining_phase::RetrainingPhase;
pub use training_path_decision::TrainingPathDecision;
pub(crate) use counts_state::CountsState;
pub(crate) use make_deterministic_provider::make_deterministic_provider;
pub(crate) use provider_handle::ProviderHandle;
pub(crate) use provider_slot::ProviderSlot;
use commit_chunk_sizes::{COMMIT_CHUNK_ITEMS, COMMIT_CHUNK_ROWS};

// `impl Corpus` methods, one method per file (a private helper with its only caller).
mod active_chunks;
mod begin_deferred_vector_index;
mod bm25_top_k_by_source;
mod build_slot;
mod chunk_for_estate;
mod corpus_merkle_root;
mod count;
mod default_slot;
mod destroy_recall_index;
mod embed;
mod embed_concurrency_cap;
mod embed_float;
mod estate_clocks;
mod expunge;
mod global_corpus_merkle_root;
mod import_shard_items;
mod indexed_source_ids;
mod ingest;
mod ingest_batch;
mod ingest_batch_import;
mod ingest_batch_import_sharded;
mod load_trained_provider;
mod maintained_vocab_anchor;
mod model_id;
mod open;
mod open_many;
#[cfg(any(test, feature = "test-seams"))]
mod open_with_provider;
mod owed_erasure_cleanup;
mod persist_maintained_counts;
mod publish_vector_index;
mod ranking_sources;
mod recall;
mod reconcile_erasure_derived_state;
mod record_committed_window;
mod reembed_chunks;
mod reindex;
mod reindex_with_budget;
mod remove;
mod remove_at;
mod score_sub_spans;
mod set_encode_speed;
mod shared_vector_store;
mod slot_model_version;
mod source_ids_for_chunks;
mod supports_float;
mod train_and_persist_basis;
mod train_and_persist_basis_with_budget;
mod training_path_decisions;
mod write_bundle_window;
