//! MIHIndex: Binary Multi-Index Hashing, sub-linear EXACT Hamming k-NN.
//!
//! The whole point of MIH is that it is EXACT. The pigeonhole proposition
//! (`docs/specs/RETRIEVAL_ALGORITHMS_REFERENCE_v0.1.md` §1.1) guarantees: if two codes differ
//! in at most r bits total, at least one band matches within ⌊r/m⌋ bits.
//! Probing each band's hash table for all substrings within the per-band
//! radius and unioning candidates yields every true r-neighbour — no false
//! negatives. False positives are removed by exact full-distance check via
//! EngramLib (I-7). The result is bit-for-bit identical to BruteForceIndex
//! on the same inputs.
//!
//! Purpose: MIHIndex is exact, so its results must equal BruteForceIndex on
//! the same inputs. The §1.10 MIH test vectors of
//! docs/specs/RETRIEVAL_ALGORITHMS_REFERENCE_v0.1.md and SYNAPSEKIT_SPEC C-14
//! (top-K boundary ties on the shared fixture) pin this, and
//!   the `gate_mih1_m4` … `gate_mih5_delete` tests in this module's `tests`
//!   block compare MIHIndex results against BruteForceIndex on small
//!   hand-built record sets (`gate_test` helper), and the `fuzz_*` tests do
//!   the same on randomised inputs across seeds, n, k, and m ∈ {4,8,16,32}.
//!   BruteForceIndex is the oracle in every one of them.
//!
//! Key invariants (`docs/specs/RETRIEVAL_ALGORITHMS_REFERENCE_v0.1.md` §1.8):
//!   1. Band order 0,1,...,m−1. Fixed.
//!   2. Flip-combination enumeration: colex order, ascending subset size (§1.3).
//!      Only matters for trace reproducibility; final output is sort-invariant.
//!   3. PostingList ids kept SORTED ASCENDING (§1.2 invariant). Candidate
//!      streams deterministic without relying on HashMap iteration order.
//!   4. k-NN retention: retained = k codes minimising (dist, vec_hash, key)
//!      lexicographically, key being the full VectorRecordKey. Bounded
//!      max-heap evicts by (dist DESC, vec_hash DESC, key DESC).
//!   5. Result order: (dist ASC, vec_hash ASC, key ASC) — SPEC B-6.
//!   6. Integer-only: distances are u32 via EngramLib. No floats.
//!   7. m is pinned config, never auto-derived (§1.6).
//!
//! Conformance restriction (§1.7 note): m ∈ {4,8,16,32} only. sub_bits ∈
//! {64,32,16,8} — each band lies within one u64 word, no word-straddle needed.
//!
//! I-7: ALL Hamming distances through EngramLib
//! (which routes to SubstrateKernel). MIH does candidate generation; the
//! kernel does every distance. This module uses XOR only for index work, never
//! for a distance: the Gosper's-hack step in `colex_flip_masks` (combination
//! enumeration) and the bucket lookup key `query_sub ^ flip_mask` in
//! `enumerate_band_candidates_counted`.
//!
//! Enumeration-budget guard:
//!   Progressive-radius expansion is cheap when the k nearest codes are close
//!   to the probe.
//!   On sparse/random data the k-th best Hamming distance can be ~120 bits,
//!   causing the per-band colex enumeration to reach C(64,30) =
//!   1620288010530347424 (about 1.6 × 10^18) masks — a hang. The guard tracks a running `mask_count` and, before each new
//!   radius band, checks whether the projected total would exceed the budget
//!   B = max(n, 2^20). When the budget would be exceeded and the heap is not
//!   yet exact, the query falls back to a full O(n) brute-scan over `codes`
//!   (already in memory). The brute scan reuses BoundedMaxHeap and EngramLib
//!   distances — output is provably identical to BruteForceIndex. The fallback
//!   degrades latency, never correctness. The `synapsekit.mih.enumeration_fallback`
//!   metric is emitted on fallback so operators see when m is poorly chosen.
//!   The `cumulative_choose` function and the projection arithmetic are
//!   integer-only, so the fallback radius is reproducible across platforms.

use std::collections::HashMap;

use crate::engine::hit::DenseHit;
use crate::engine::key::VectorRecordKey;
use crate::engine::metric::{BinaryMetric, DenseMetric};
use crate::engine::payload::{VectorKind, VectorPayload};
use crate::engine::seam::{DenseIndex, IndexKind, MetadataFilter};
use crate::error::SynapseKitError;
use engram_lib::{Engram, EngramLib};
use intellectus_lib::{report, StatSample};
mod bounded_max_heap;
mod brute_scan;
mod colex_flip_masks;
mod construction;
mod cumulative_choose;
mod dense_index_impl;
mod enumerate_band_candidates;
mod extract_band;
mod knn;
mod mih_band_count;
mod slots;
mod substring_table;
#[cfg(test)]
mod tests;

pub(crate) use cumulative_choose::cumulative_choose;
pub use mih_band_count::MIHBandCount;
use bounded_max_heap::BoundedMaxHeap;
use colex_flip_masks::colex_flip_masks;
use extract_band::extract_band;
use substring_table::SubstringTable;

// ── MIHIndex ─────────────────────────────────────────────────────────────────

/// Binary Multi-Index Hashing index. Sub-linear EXACT Hamming k-NN.
///
/// The result of every `search` call is
/// bit-for-bit identical to `BruteForceIndex::search` on the same inputs.
///
/// Configuration: `band_count` ∈ {M4, M8, M16, M32}.
/// `mask_budget`: optional fixed override for the enumeration budget.
///   None means compute dynamically as max(n, 2^20) at query time.
/// Thread-safety: not internally synchronized; callers wrap in `Mutex` if shared.
/// Internal identity: full `VectorRecordKey` (not just `item_id`). This means
/// two distinct vectors sharing the same `item_id` but differing in
/// `vector_index` or `model_id` are each retained and returned independently
/// — consistent with the VectorStore UNIQUE constraint (item_id, vector_index,
/// model_id, generation).
#[derive(Debug)]
pub struct MIHIndex {
    /// Number of bands m.
    m: u32,
    /// Bits per band: 256 / m.
    sub_bits: u32,
    /// Maximum cumulative flip-mask evaluations per query.
    /// None means use the dynamic max(n, 2^20) formula at query time.
    /// A fixed Some(budget) overrides the formula — useful in tests
    /// that need deterministic fallback thresholds.
    mask_budget: Option<usize>,
    /// m substring hash tables, one per band.
    tables: Vec<SubstringTable>,
    /// Storage is by SLOT: a record gets the next integer slot when it is
    /// inserted, and the slot vectors hold its full VectorRecordKey, its
    /// 256-bit code (for the exact full-distance re-check, I-7) and the
    /// FNV-1a of the code's wire bytes (the heap's tie key, §1.8 rule 4,
    /// computed once per record instead of once per candidate visit).
    /// `slot_of` maps a live key back to its slot for upsert and removal.
    /// A removed record's slot stays in place (its postings are dropped, so
    /// no query reaches it) and `live_count` is the number of records a
    /// search can return; a re-added key takes a fresh slot. Slots are per
    /// full key, so two vectors sharing an item_id each have their own.
    slot_keys: Vec<VectorRecordKey>,
    slot_codes: Vec<Engram>,
    slot_hashes: Vec<u64>,
    slot_of: HashMap<VectorRecordKey, u32>,
    live_count: usize,
}
