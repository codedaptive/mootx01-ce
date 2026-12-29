//! Hash-on-write fixtures: the merged-row hash, the parent chain, the hashing store.

use persistence_kit::hashing_row_store::{HashOnWriteConfig, HashingRowStore};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::observer::{DirtyChainEvent, DirtyChainHub};
use persistence_kit::storage::Storage;
use persistence_kit::types::TypedValue;
use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;
use substrate_types::content_hash::ContentHash;
use uuid::Uuid;

/// Hash function that encodes the sorted column-name set (excluding `content_hash`)
/// in bytes 16–31. Different column sets → different fingerprints → mis-hashes
/// are detectable. The implementation strips `content_hash` before calling this,
/// so it must not appear in `values` when this function is called.
pub(super) fn merged_row_hash(
    _table: &str,
    row_key: Uuid,
    values: &BTreeMap<String, TypedValue>,
) -> ContentHash {
    let mut bytes = [0u8; 32];
    // Bytes 0–15: row key UUID.
    bytes[..16].copy_from_slice(row_key.as_bytes());
    // Bytes 16–31: fingerprint of sorted column names.
    let mut sorted_keys: Vec<_> = values.keys().collect();
    sorted_keys.sort();
    let key_string: String = sorted_keys.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(",");
    let key_bytes = key_string.as_bytes();
    let copied = 16.min(key_bytes.len());
    bytes[16..16 + copied].copy_from_slice(&key_bytes[..copied]);
    ContentHash::new(bytes)
}

fn merged_row_parent_chain(_table: &str, _row_key: Uuid) -> Option<(Uuid, Uuid)> {
    Some((
        Uuid::parse_str("aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa").unwrap(),
        Uuid::parse_str("bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb").unwrap(),
    ))
}

pub(super) fn make_merged_hash_store(storage: &InMemoryStorage) -> (HashingRowStore, std::sync::mpsc::Receiver<DirtyChainEvent>) {
    let hub = Arc::new(DirtyChainHub::new());
    let rx = hub.subscribe();
    let config = HashOnWriteConfig {
        hashable_tables: HashSet::from(["entries".to_string()]),
        hash_provider: Box::new(merged_row_hash),
        parent_chain_provider: Box::new(merged_row_parent_chain),
    };
    let store = HashingRowStore::new(storage.row_store(), config, Some(hub));
    (store, rx)
}
