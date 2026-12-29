//! CachingRowStore: in-memory LRU hot tier wrapping any RowStore.
//!
//! Synchronous throughout: the `RowStore` trait is synchronous, since the in-process
//! backends do no real I/O. Thread-safety is achieved via `Arc<CachingRowStore>`
//! with `Mutex<CacheState>` for mutable hot-tier state.
//!
//! Cache key: (table, UUID key, AsOfCoordinate). A present read and an
//! as-of snapshot read of the same row are distinct cache entries. Snapshot reads
//! (AsOf(hlc)) against pinned immutable views are safely cacheable because the GC
//! pin prevents vacuum of pinned rows. Present reads remain invalidation-driven.
//!
//! Parent-chain callback: when a write mutates a hashable row, the
//! optional parent_chain_provider returns the Merkle-aggregate parent
//! chain (e.g. drawer→room→wing). CachingRowStore evicts cached
//! aggregates for every node in the chain.
//!
//! Sensitivity gate: rows whose `provenance` column encodes a sensitivity
//! level above the configured threshold — or equal to Secret (ordinal 3) —
//! are never admitted. Absent column → admit; unparseable value or
//! unrecognised bit pattern → reject (fail closed).
//! Encoding per the provenance bitmap layout:
//!   field = (raw_i64 >> 30) & 0x3F   (bits [35:30])
//!   raw 0 = Normal, 16 = Elevated, 32 = Restricted, 48 = Secret (scale-gapped)
//! EstateCacheConfig.sensitivity_threshold is an ordinal (0–2); the gate maps
//! scale-gapped raw values to ordinals before comparing.
//!
//! LRU eviction fires when estimated hot-tier bytes exceed `ceiling_bytes`.
//! `ceiling_bytes == 0` means no limit.

mod admission;
mod cache_state;
mod construction;
mod extract_key;
mod parent_chain_provider;
mod row_store_impl;
mod temporal_cache_key;
mod temporal_query;
#[cfg(any(test, feature = "test-support"))]
mod test_seams;
mod transaction_cache_eviction;

pub use parent_chain_provider::ParentChainProvider;
pub(crate) use transaction_cache_eviction::TransactionCacheEviction;

use crate::cache_config::EstateCacheConfig;
use crate::row_store::RowStore;
use crate::types::{RowHandle, StorageRow};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use substrate_types::AsOfCoordinate;

// ─────────────────────────────────────────────────────────────────
// Temporal cache key
// ─────────────────────────────────────────────────────────────────

/// Internal key type that adds the temporal coordinate to a RowHandle.
/// A present read and an as-of snapshot read of the same row produce
/// distinct keys, so they occupy separate cache entries.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct TemporalCacheKey {
    handle: RowHandle,
    as_of: AsOfCoordinate,
}

// ─────────────────────────────────────────────────────────────────
// Internal cache state
// ─────────────────────────────────────────────────────────────────

struct CacheEntry {
    row: StorageRow,
    access_order: u64, // higher = more recently used
    byte_size: usize,
}

struct CacheState {
    entries: HashMap<TemporalCacheKey, CacheEntry>,
    access_counter: u64,
    total_bytes: usize,
    generation: u64,
}

// ─────────────────────────────────────────────────────────────────
// CachingRowStore
// ─────────────────────────────────────────────────────────────────

/// In-memory LRU hot tier wrapping any `RowStore`. Thread-safe via `Mutex<CacheState>`.
///
/// Pass `EstateCacheConfig::disabled()` for a zero-overhead passthrough.
pub struct CachingRowStore {
    backing: Arc<dyn RowStore>,
    config: EstateCacheConfig,
    parent_chain_provider: Option<ParentChainProvider>,
    state: Mutex<CacheState>,
}

