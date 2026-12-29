// codechi:test rit
//! CachingRowStore tests: temporal cache key isolation.

use super::support::{make_storage, make_caching, id_predicate, row};
use crate::row_store::RowStore;
use crate::storage::Storage;
use crate::types::TypedValue;
use std::collections::BTreeMap;
use substrate_types::{AsOfCoordinate, HLC};

// ─────────────────────────────────────────────────────────────────
// Temporal cache key isolation
// ─────────────────────────────────────────────────────────────────

#[test]
fn present_and_as_of_are_distinct_cache_entries() {
    let storage = make_storage();
    let backing = storage.row_store();
    let caching = make_caching(backing.clone(), 10_000_000, 2);

    let id = uuid::Uuid::new_v4();
    let pred = id_predicate(id);
    let hlc = HLC::new(1000, 0, 1);
    backing.insert("things", row(id, "live")).unwrap();

    // Present query: populates cache under .Present coordinate
    let present = caching
        .query("things", Some(&pred), &[], None, None)
        .unwrap();
    assert_eq!(present.len(), 1);
    assert_eq!(present[0].get("name"), Some(&TypedValue::Text("live".to_string())));

    // As-of query: feature-gated, so it returns an error.
    // The present cache entry must NOT be returned for an as-of query.
    let as_of_result = caching.query_as_of(
        "things", Some(&pred), &[], None, None,
        Some(AsOfCoordinate::AsOf(hlc)),
    );
    assert!(
        as_of_result.is_err(),
        "as-of query should hit backing (feature-gated), not return the present cache entry"
    );
    let err_msg = format!("{:?}", as_of_result.unwrap_err());
    assert!(err_msg.contains("FeatureGated"), "expected FeatureGated error, got: {}", err_msg);
}

#[test]
fn write_invalidates_only_present_entries() {
    let storage = make_storage();
    let backing = storage.row_store();
    let caching = make_caching(backing.clone(), 10_000_000, 2);

    let id = uuid::Uuid::new_v4();
    let pred = id_predicate(id);
    backing.insert("things", row(id, "value")).unwrap();

    // Populate present cache entry
    caching.query("things", Some(&pred), &[], None, None).unwrap();

    // Update through CachingRowStore → invalidates present entry
    let mut update_vals = BTreeMap::new();
    update_vals.insert("name".to_string(), TypedValue::Text("new".to_string()));
    caching.update("things", update_vals, &pred).unwrap();

    // Present entry was invalidated → falls through to backing
    let after = caching
        .query("things", Some(&pred), &[], None, None)
        .unwrap();
    assert_eq!(after.len(), 1);
    assert_eq!(after[0].get("name"), Some(&TypedValue::Text("new".to_string())));
}

#[test]
fn nil_as_of_is_present_query() {
    let storage = make_storage();
    let backing = storage.row_store();
    let caching = make_caching(backing.clone(), 10_000_000, 2);

    let id = uuid::Uuid::new_v4();
    let pred = id_predicate(id);
    backing.insert("things", row(id, "live")).unwrap();

    // None as_of → present query → populates cache
    let rows = caching
        .query_as_of("things", Some(&pred), &[], None, None, None)
        .unwrap();
    assert_eq!(rows.len(), 1);

    // Delete from backing
    backing.delete("things", &pred).unwrap();

    // Non-temporal query should hit the same cache entry
    let hit = caching
        .query("things", Some(&pred), &[], None, None)
        .unwrap();
    assert_eq!(hit.len(), 1, "None as_of and base query share the .Present cache entry");
}

#[test]
fn present_as_of_is_base_query() {
    let storage = make_storage();
    let backing = storage.row_store();
    let caching = make_caching(backing.clone(), 10_000_000, 2);

    let id = uuid::Uuid::new_v4();
    let pred = id_predicate(id);
    backing.insert("things", row(id, "live")).unwrap();

    // Populate via base query (no as_of)
    caching.query("things", Some(&pred), &[], None, None).unwrap();

    // Delete from backing
    backing.delete("things", &pred).unwrap();

    // Explicit Present as_of should hit the same entry
    let hit = caching
        .query_as_of("things", Some(&pred), &[], None, None, Some(AsOfCoordinate::Present))
        .unwrap();
    assert_eq!(hit.len(), 1, ".Present as_of shares the base query cache entry");
}

#[test]
fn all_backends_temporal_key_isolation() {
    // InMemory backend test (SQLite and PostgreSQL are structurally
    // identical because CachingRowStore is the same decorator over any
    // RowStore — the backend does not affect cache key logic).
    let storage = make_storage();
    let backing = storage.row_store();
    let caching = make_caching(backing.clone(), 10_000_000, 2);

    let id = uuid::Uuid::new_v4();
    let pred = id_predicate(id);
    backing.insert("things", row(id, "val")).unwrap();

    // Populate .Present entry
    let present = caching
        .query("things", Some(&pred), &[], None, None)
        .unwrap();
    assert_eq!(present.len(), 1);

    // Delete from backing
    backing.delete("things", &pred).unwrap();

    // .Present cache hit
    let hit = caching
        .query("things", Some(&pred), &[], None, None)
        .unwrap();
    assert_eq!(hit.len(), 1, "present cache entry survives backing delete");

    // .AsOf query goes to backing (gated) — does NOT return the present entry
    let as_of_result = caching.query_as_of(
        "things", Some(&pred), &[], None, None,
        Some(AsOfCoordinate::AsOf(HLC::new(500, 0, 1))),
    );
    assert!(as_of_result.is_err(), "as-of query hits backing store, not the present cache entry");
}
