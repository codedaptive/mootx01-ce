// bundle_store.rs: the module index plus the `BundleStore` struct, whose private fields the child impl files read.
//! BundleStore: persistence-kit-backed chunks table. Schema v5 stores full-width HLC
//! columns and uses HashingRowStore for hash-on-write.
//!
//! Telemetry: `report!` calls (IntellectusLib) sit at the operation boundary, after the
//! batch completes, so the reports do not alter what is stored. `insert` reads SystemTime::now() for
//! start_ts and end_ts, the latency timing only; the disabled-monitoring path does not short-circuit
//! these clock reads. What is stored never depends on them: `created_at` is the caller's instant.

use persistence_kit::{HashingRowStore, Storage};
use std::sync::Arc;

// Private helpers the child files share.
mod parent_chain_cache;
use parent_chain_cache::ParentChainCache;
mod corpus_uuid;
use corpus_uuid::{corpus_root_uuid, corpus_uuid};
mod stored_chunk_id;
use stored_chunk_id::stored_chunk_id;
mod decode_chunk;
use decode_chunk::decode_chunk;

// Crate-visible free functions over a caller's row store.
mod rollup_corpus_merkle_root;
pub(crate) use rollup_corpus_merkle_root::rollup_corpus_merkle_root;
mod scrub_source_in;
pub(crate) use scrub_source_in::scrub_source_in;
mod held_source_stamp_in;
pub(crate) use held_source_stamp_in::held_source_stamp_in;
mod covered_source_chunk_ids_in;
pub(crate) use covered_source_chunk_ids_in::covered_source_chunk_ids_in;

// `impl BundleStore`, by concern.
mod schema_declaration;
mod derive_chunk_hlc;
mod hlc_order;
mod open;
mod insert;
mod chunk_reads;
mod source_reads;
mod erasure_inventory;
mod latest_hlc;
mod chunk_listing;
mod corpus_merkle_root_value;
use corpus_merkle_root_value::corpus_merkle_root_value;
mod corpus_merkle_roots;

// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated, byte-identical
// Swift+Rust implementations of every primitive listed in
// docs/engineering/HARNESS_REFERENCE.md. If you
// need a SimHash, Hamming distance, OR-reduce, Fingerprint256 op,
// HammingNN top-K, HLC tick, AuditGate admit, MatrixDecay, audit-
// log fold, Bradley-Terry update, NMF, FFT, eigenvalue centrality,
// or any other substrate primitive, it's already in substrate-types,
// substrate-kernel, or substrate-ml. CI catches drift four ways.
// ─────────────────────────────────────────────────────────────────

pub struct BundleStore {
    storage: Arc<dyn Storage>,
    /// The hashing decorator wrapping the raw row store. Intercepts
    /// inserts to hashable tables, computes ContentHash via
    /// MerkleHash::leaf, and emits DirtyChainEvents for Merkle rollup.
    hashing_row_store: Arc<HashingRowStore>,
    /// Pre-insert cache for the HashParentChainProvider callback.
    parent_chain_cache: Arc<ParentChainCache>,
}
