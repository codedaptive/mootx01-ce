// codechi:test zit
//! CachingRowStore tests: parent-chain invalidation.

use super::support::{make_storage, make_caching, row, node_id_predicate, node_row};
use crate::cache_config::EstateCacheConfig;
use crate::caching_row_store::{CachingRowStore, ParentChainProvider};
use crate::row_store::RowStore;
use crate::storage::Storage;
use crate::types::{RowHandle, TypedValue};
use std::collections::BTreeMap;
use std::sync::Arc;

// ─────────────────────────────────────────────────────────────────
// Parent-chain invalidation
// ─────────────────────────────────────────────────────────────────

#[test]
fn write_evicts_parent_chain() {
    let storage = make_storage();
    let backing = storage.row_store();

    let room_id = uuid::Uuid::new_v4();
    let wing_id = uuid::Uuid::new_v4();

    // Parent-chain callback: for any write, returns room and wing
    // as parents whose cached aggregates should be invalidated.
    let provider: ParentChainProvider = Box::new(move |_table, _key| {
        vec![
            RowHandle::new("nodes", room_id),
            RowHandle::new("nodes", wing_id),
        ]
    });

    let caching = Arc::new(CachingRowStore::with_parent_chain(
        backing.clone(),
        EstateCacheConfig::new(true, 10_000_000, 2),
        provider,
    ));

    // Insert parent nodes and populate their cache entries
    backing.insert("nodes", node_row(room_id, "room-hash")).unwrap();
    backing.insert("nodes", node_row(wing_id, "wing-hash")).unwrap();

    let room_pred = node_id_predicate(room_id);
    let wing_pred = node_id_predicate(wing_id);

    caching.query("nodes", Some(&room_pred), &[], None, None).unwrap();
    caching.query("nodes", Some(&wing_pred), &[], None, None).unwrap();

    // Update parent node values in backing directly (simulating a
    // re-computed Merkle root that hasn't gone through CachingRowStore)
    let mut room_update = BTreeMap::new();
    room_update.insert("merkle_root".to_string(), TypedValue::Text("room-hash-v2".to_string()));
    backing.update("nodes", room_update, &room_pred).unwrap();

    let mut wing_update = BTreeMap::new();
    wing_update.insert("merkle_root".to_string(), TypedValue::Text("wing-hash-v2".to_string()));
    backing.update("nodes", wing_update, &wing_pred).unwrap();

    // Insert a child row through CachingRowStore — triggers parent-chain
    // callback which evicts room and wing cache entries
    let child_id = uuid::Uuid::new_v4();
    caching.insert("things", row(child_id, "child")).unwrap();

    // Room and wing cache entries should be evicted; next query falls
    // through to backing store which has the updated values
    let room_after = caching
        .query("nodes", Some(&room_pred), &[], None, None)
        .unwrap();
    assert_eq!(room_after.len(), 1);
    assert_eq!(
        room_after[0].get("merkle_root"),
        Some(&TypedValue::Text("room-hash-v2".to_string())),
        "room cache entry evicted by parent-chain invalidation"
    );

    let wing_after = caching
        .query("nodes", Some(&wing_pred), &[], None, None)
        .unwrap();
    assert_eq!(wing_after.len(), 1);
    assert_eq!(
        wing_after[0].get("merkle_root"),
        Some(&TypedValue::Text("wing-hash-v2".to_string())),
        "wing cache entry evicted by parent-chain invalidation"
    );
}

#[test]
fn write_without_callback_no_chain_invalidation() {
    let storage = make_storage();
    let backing = storage.row_store();

    // No parent-chain provider: the default behaviour.
    let caching = make_caching(backing.clone(), 10_000_000, 2);

    let node_id = uuid::Uuid::new_v4();
    backing.insert("nodes", node_row(node_id, "hash-v1")).unwrap();
    let node_pred = node_id_predicate(node_id);

    // Populate node cache entry
    caching.query("nodes", Some(&node_pred), &[], None, None).unwrap();

    // Insert a child row (no callback registered)
    let child_id = uuid::Uuid::new_v4();
    caching.insert("things", row(child_id, "child")).unwrap();

    // Delete node from backing to test whether cache entry survives
    backing.delete("nodes", &node_pred).unwrap();

    // Node cache entry should still be present (not evicted)
    let node_after = caching
        .query("nodes", Some(&node_pred), &[], None, None)
        .unwrap();
    assert_eq!(node_after.len(), 1, "no callback → node cache entry survives");
    assert_eq!(
        node_after[0].get("merkle_root"),
        Some(&TypedValue::Text("hash-v1".to_string()))
    );
}

#[test]
fn external_invalidation_fires_parent_chain() {
    let storage = make_storage();
    let backing = storage.row_store();

    let room_id = uuid::Uuid::new_v4();
    let provider: ParentChainProvider = Box::new(move |_table, _key| {
        vec![RowHandle::new("nodes", room_id)]
    });

    let caching = Arc::new(CachingRowStore::with_parent_chain(
        backing.clone(),
        EstateCacheConfig::new(true, 10_000_000, 2),
        provider,
    ));

    // Insert and cache the room node
    backing.insert("nodes", node_row(room_id, "hash")).unwrap();
    let room_pred = node_id_predicate(room_id);
    caching.query("nodes", Some(&room_pred), &[], None, None).unwrap();

    // Update room in backing directly
    let mut update = BTreeMap::new();
    update.insert("merkle_root".to_string(), TypedValue::Text("hash-v2".to_string()));
    backing.update("nodes", update, &room_pred).unwrap();

    // External invalidation (simulating CacheInvalidator path)
    let child_id = uuid::Uuid::new_v4();
    caching.invalidate("things", Some(child_id));

    // Room cache should be evicted
    let room_after = caching
        .query("nodes", Some(&room_pred), &[], None, None)
        .unwrap();
    assert_eq!(
        room_after[0].get("merkle_root"),
        Some(&TypedValue::Text("hash-v2".to_string())),
        "external invalidation also fires parent-chain callback"
    );
}
