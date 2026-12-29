// codechi:test zit
//! CachingRowStore tests: cache miss and hit.

use super::support::{make_storage, make_caching, id_predicate, row};
use crate::row_store::RowStore;
use crate::storage::Storage;
use crate::types::TypedValue;

// ─────────────────────────────────────────────────────────────────
// Cache miss / hit
// ─────────────────────────────────────────────────────────────────

#[test]
fn cache_miss_falls_through_to_backing() {
    let storage = make_storage();
    let backing = storage.row_store();
    let caching = make_caching(backing.clone(), 10_000_000, 2);

    let id = uuid::Uuid::new_v4();
    backing.insert("things", row(id, "alice")).unwrap();

    let rows = caching
        .query("things", Some(&id_predicate(id)), &[], None, None)
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].get("name"), Some(&TypedValue::Text("alice".to_string())));
}

#[test]
fn cache_miss_populates_hot_tier() {
    let storage = make_storage();
    let backing = storage.row_store();
    let caching = make_caching(backing.clone(), 10_000_000, 2);

    let id = uuid::Uuid::new_v4();
    let pred = id_predicate(id);
    backing.insert("things", row(id, "bob")).unwrap();

    // First query: miss → populates
    caching.query("things", Some(&pred), &[], None, None).unwrap();

    // Delete from backing directly (bypasses CachingRowStore)
    backing.delete("things", &pred).unwrap();

    // Second query: cache hit → returns pre-delete snapshot
    let hit = caching
        .query("things", Some(&pred), &[], None, None)
        .unwrap();
    assert_eq!(hit.len(), 1, "second query should hit the cache");
    assert_eq!(hit[0].get("name"), Some(&TypedValue::Text("bob".to_string())));
}

#[test]
fn cache_hit_matches_backing_result() {
    let storage = make_storage();
    let backing = storage.row_store();
    let caching = make_caching(backing.clone(), 10_000_000, 2);

    let id = uuid::Uuid::new_v4();
    let pred = id_predicate(id);
    backing.insert("things", row(id, "charlie")).unwrap();

    let from_backing = caching
        .query("things", Some(&pred), &[], None, None)
        .unwrap();
    let from_cache = caching
        .query("things", Some(&pred), &[], None, None)
        .unwrap();

    assert_eq!(from_backing.len(), from_cache.len());
    assert_eq!(from_backing[0].get("name"), from_cache[0].get("name"));
}

#[test]
fn caching_count_grouped_forwards_to_backing() {
    use crate::{GroupKey, RowGroupCount};

    let storage = make_storage();
    let backing = storage.row_store();
    let caching = make_caching(backing.clone(), 10_000_000, 2);
    backing.insert("things", row(uuid::Uuid::new_v4(), "A")).unwrap();
    backing.insert("things", row(uuid::Uuid::new_v4(), "a")).unwrap();

    let group_by = GroupKey::AsciiLowercased("name".to_string());
    let expected = vec![RowGroupCount { key: Some("a".to_string()), count: 2 }];
    assert_eq!(backing.count_grouped("things", &group_by, None).unwrap(), expected);
    assert_eq!(caching.count_grouped("things", &group_by, None).unwrap(), expected);
}
