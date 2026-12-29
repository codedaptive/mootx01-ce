//! HashingRowStore: decorator that intercepts RowStore writes (insert,
//! update, upsert) and computes a ContentHash for rows in hashable tables.
//!
//! Emits a `DirtyChainEvent` carrying the three-identifier Merkle
//! containment chain so downstream consumers (Merkle rollup, cache
//! invalidation) can incrementally re-root without a full-tree scan.
//!
//! PersistenceKit does not depend on substrate-lib or substrate-kernel.
//! The hash function is a callback (`ContentHashProvider`) injected at
//! construction time — the consuming kit (e.g. LocusKit) imports
//! substrate-lib and supplies `MerkleHash::leaf` or an accelerated kernel
//! dispatch. This keeps PersistenceKit kernel-agnostic: the accelerated
//! SHA-256 path (sha2 crate on Rust, CryptoKit on Apple) lives in the
//! callback supplier, not here.
//!
//! Decorator chain: caller → HashingRowStore → CachingRowStore → backend.

mod content_hash_provider;
mod hash_on_write_config;
mod hash_parent_chain_provider;
mod hashing;
mod row_store_impl;

pub use content_hash_provider::ContentHashProvider;
pub use hash_on_write_config::HashOnWriteConfig;
pub use hash_parent_chain_provider::HashParentChainProvider;

use crate::observer::DirtyChainHub;
use crate::row_store::RowStore;
use crate::types::RowKey;
use std::sync::Arc;
use substrate_types::content_hash::ContentHash;

/// A `RowStore` decorator that intercepts writes to hashable tables,
/// computes a ContentHash via a caller-supplied callback, and emits
/// `DirtyChainEvent` notifications to registered observers.
///
/// Writes to non-hashable tables pass through unmodified.
/// Read operations (query, count) delegate directly to the backing store.
pub struct HashingRowStore {
    backing: Arc<dyn RowStore>,
    config: HashOnWriteConfig,
    dirty_chain_hub: Option<Arc<DirtyChainHub>>,
}

struct AugmentResult {
    row_key: RowKey,
    content_hash: ContentHash,
    parent_node_id: uuid::Uuid,
    grandparent_node_id: uuid::Uuid,
}
