//! BruteForceIndex: binary brute-force dense index.
//!
//! This is the conformance oracle: all binary search paths (MIH) are gated against its output.
//!
//! I-7 (arch spec §3.1 / §3.4): **SynapseKit performs NO Hamming math.**
//! Every distance computation is delegated to `engram_lib::EngramLib::distances`
//! which routes through `SubstrateKernel::hamming_distance_batch` —
//! four-way conformance-gated. There is no XOR/popcount in this file.
//!
//! Deterministic ordering (SPEC B-6):
//!   primary: `raw_distance` ascending (nearer first);
//!   tie-break: vec_hash (FNV-1a content hash) ascending, then the full
//!   `key` ascending (item_id first) as the final backstop.
//! This total order is applied over ALL candidates, then truncated to k.
//! The tie-break is vec_hash (FNV-1a content hash) then item_id, not
//! insertion order — which is why we use `EngramLib::distances` (all
//! distances) rather than `EngramLib::find_nearest` (top-k by
//! insertion-index tie-break).
//!
//! Thread-safety: `BruteForceIndex` holds its state behind a `Mutex`-free
//! mutable reference; callers that share an index across threads must
//! use their own synchronisation. The index is typically
//! owned by a single-threaded executor or wrapped in `Arc<Mutex<_>>`.

use crate::engine::hit::DenseHit;
use crate::engine::key::VectorRecordKey;
use crate::engine::metric::DenseMetric;
use crate::engine::payload::{VectorKind, VectorPayload};
use crate::engine::resident::{model_major_order, ResidentVectorArray};
use crate::engine::resident_cell::ResidentCell;
use crate::engine::seam::{DenseIndex, IndexKind, MetadataFilter};
use crate::error::SynapseKitError;
use std::collections::HashMap;
use engram_lib::{Engram, EngramLib};
use std::ops::Deref;
use std::sync::RwLockReadGuard;

mod array_source;
mod array_view;
mod brute_force_index_default;
mod dense_index_impl;
mod engram_decoding;
mod new;
mod slot_helpers;
mod slot_map;
#[cfg(test)]
mod tests;

pub use array_view::ArrayView;

/// The binary brute-force dense index.
///
/// `.binary(.hamming)` and `.binary(.jaccard)` are supported. Float
/// metrics return `SynapseKitError::InvalidPayload`.
#[derive(Debug)]
pub struct BruteForceIndex {
    /// The index's own array; empty while the index follows a store's cell.
    array: ResidentVectorArray,
    /// The resident cell of a `ResidentArrayStore` this index reads instead of
    /// holding its own copy (`follow`). Holding no copy of the store's buffers
    /// is what lets the store append in place; a `build`, `replace_array`,
    /// `add` or `remove` ends the following and the index works on its own
    /// array again.
    followed: Option<ResidentCell>,
    /// The cell generation `live_slots_by_item` was derived under, compared on
    /// each keyed lookup while following: the store appends and tombstones
    /// behind the index's back, so a map built under an older generation no
    /// longer names the live slots.
    slot_map_generation: u64,
    /// Live slots by `item_id`, built on first keyed lookup after any
    /// wholesale replacement of `array` (`build`, `replace_array`) and kept
    /// current by `add` and `remove`. A keyed removal or upsert then costs
    /// the item's own slots instead of a scan (and per-call copy) of every
    /// slot; an item holds a handful of vectors, so the vec stays tiny.
    live_slots_by_item: Option<HashMap<String, Vec<usize>>>,
    /// Number of times `live_slots_by_item` was built from the array.
    /// Test instrumentation: N keyed removals against an unchanged array
    /// must cost one build, not N scans.
    slot_map_build_count: usize,
}
