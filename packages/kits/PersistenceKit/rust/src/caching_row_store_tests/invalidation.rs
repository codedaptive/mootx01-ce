// codechi:test zit
//! CachingRowStore tests: write-through and observer-driven invalidation.

use super::support::{make_storage, make_caching, id_predicate, row};
use crate::cache_invalidator::CacheInvalidator;
use crate::observer::StorageEvent;
use crate::row_store::RowStore;
use crate::storage::Storage;
use crate::types::TypedValue;
use std::collections::{BTreeMap, BTreeSet};

// ─────────────────────────────────────────────────────────────────
// Write-through invalidation
// ─────────────────────────────────────────────────────────────────

#[test]
fn update_invalidates_cache_entry() {
    let storage = make_storage();
    let backing = storage.row_store();
    let caching = make_caching(backing.clone(), 10_000_000, 2);

    let id = uuid::Uuid::new_v4();
    let pred = id_predicate(id);
    backing.insert("things", row(id, "before")).unwrap();

    caching.query("things", Some(&pred), &[], None, None).unwrap();

    let mut update_vals = BTreeMap::new();
    update_vals.insert("name".to_string(), TypedValue::Text("after".to_string()));
    caching.update("things", update_vals, &pred).unwrap();

    let updated = caching
        .query("things", Some(&pred), &[], None, None)
        .unwrap();
    assert_eq!(updated.len(), 1);
    assert_eq!(
        updated[0].get("name"),
        Some(&TypedValue::Text("after".to_string()))
    );
}

#[test]
fn delete_invalidates_cache_entry() {
    let storage = make_storage();
    let backing = storage.row_store();
    let caching = make_caching(backing.clone(), 10_000_000, 2);

    let id = uuid::Uuid::new_v4();
    let pred = id_predicate(id);
    backing.insert("things", row(id, "exists")).unwrap();

    caching.query("things", Some(&pred), &[], None, None).unwrap();
    caching.delete("things", &pred).unwrap();

    let after = caching
        .query("things", Some(&pred), &[], None, None)
        .unwrap();
    assert_eq!(after.len(), 0, "deleted row must not be returned from cache");
}

#[test]
fn upsert_invalidates_cache_entry() {
    let storage = make_storage();
    let backing = storage.row_store();
    let caching = make_caching(backing.clone(), 10_000_000, 2);

    let id = uuid::Uuid::new_v4();
    let pred = id_predicate(id);
    backing.insert("things", row(id, "initial")).unwrap();

    caching.query("things", Some(&pred), &[], None, None).unwrap();

    let updated_row = row(id, "updated");
    caching
        .upsert("things", updated_row, &["id".to_string()])
        .unwrap();

    let after = caching
        .query("things", Some(&pred), &[], None, None)
        .unwrap();
    assert_eq!(after.len(), 1);
    assert_eq!(
        after[0].get("name"),
        Some(&TypedValue::Text("updated".to_string()))
    );
}

// ─────────────────────────────────────────────────────────────────
// StorageObserver-driven invalidation
// ─────────────────────────────────────────────────────────────────

#[test]
fn observer_event_invalidates_cache_entry() {
    let storage = make_storage();
    let backing = storage.row_store();
    let observer = storage.observer();
    let caching = make_caching(backing.clone(), 10_000_000, 2);

    let id = uuid::Uuid::new_v4();
    let pred = id_predicate(id);
    backing.insert("things", row(id, "cached")).unwrap();

    // Populate cache
    caching.query("things", Some(&pred), &[], None, None).unwrap();

    // Subscribe before the write so no events are missed
    let mut events = BTreeSet::new();
    events.insert(StorageEvent::Delete);
    let receiver = observer.observe("things", events).unwrap();
    let invalidator = CacheInvalidator::new(caching.clone(), receiver);

    // Delete directly via backing store (bypasses CachingRowStore)
    backing.delete("things", &pred).unwrap();

    // Drain pending events synchronously (Rust uses mpsc, no async needed)
    let count = invalidator.process_pending();
    assert_eq!(count, 1, "one delete event should have been processed");

    // Cache should be invalidated; backing has nothing → returns empty
    let after = caching
        .query("things", Some(&pred), &[], None, None)
        .unwrap();
    assert_eq!(after.len(), 0, "observer-driven invalidation cleared the cache");
}
