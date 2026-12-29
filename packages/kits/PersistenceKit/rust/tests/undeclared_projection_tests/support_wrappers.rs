//! The caching and hashing row-store wrappers and the checks run through both.

use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;
use persistence_kit::{
    CachingRowStore, EstateCacheConfig, HashOnWriteConfig, HashingRowStore, RowStore, TypedValue,
};
use substrate_types::content_hash::ContentHash;
use uuid::Uuid;

use super::support_asserts::*;

/// A hot-tier cache over `backing`, enabled, so the forwarding path is the one a
/// cached estate takes.
pub(super) fn caching_over(backing: Arc<dyn RowStore>) -> CachingRowStore {
    CachingRowStore::new(backing, EstateCacheConfig::new(true, 1 << 20, 0))
}

/// A hash-on-write decorator over `backing` with no hashable table, so reads are
/// forwarded untouched.
pub(super) fn hashing_over(backing: Arc<dyn RowStore>) -> HashingRowStore {
    HashingRowStore::new(
        backing,
        HashOnWriteConfig {
            hashable_tables: HashSet::new(),
            hash_provider: Box::new(no_hash),
            parent_chain_provider: Box::new(no_parent_chain),
        },
        None,
    )
}

/// A hash provider no test reads: no table is hashable.
fn no_hash(_table: &str, _row_key: Uuid, _values: &BTreeMap<String, TypedValue>) -> ContentHash {
    ContentHash::new([0u8; 32])
}

/// A parent-chain provider no test reads: no table is hashable.
fn no_parent_chain(_table: &str, _row_key: Uuid) -> Option<(Uuid, Uuid)> {
    None
}

/// Strict and lenient reads of `COLUMNS` through `rows` are both the refusal.
pub(super) fn both_refused(rows: &dyn RowStore) {
    strict_refused(rows);
    lenient_refused(rows);
}

/// Strict and lenient reads of `DECLARED_ONLY` through `rows` both return `PAIRS`.
pub(super) fn both_declared(rows: &dyn RowStore) {
    strict_declared(rows);
    lenient_declared(rows);
}
