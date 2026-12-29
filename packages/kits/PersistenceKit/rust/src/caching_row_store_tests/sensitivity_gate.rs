// codechi:test zit
//! CachingRowStore tests: the sensitivity gate on hot-tier admission.

use super::support::{make_storage, make_caching, id_predicate, row, row_with_provenance};
use crate::row_store::RowStore;
use crate::storage::Storage;
use crate::types::TypedValue;
use std::collections::BTreeMap;

// ─────────────────────────────────────────────────────────────────
// Sensitivity gate
// ─────────────────────────────────────────────────────────────────

#[test]
fn no_provenance_column_admitted() {
    let storage = make_storage();
    let backing = storage.row_store();
    let caching = make_caching(backing.clone(), 10_000_000, 0);

    let id = uuid::Uuid::new_v4();
    let pred = id_predicate(id);
    // No provenance key in values → absent → admitted
    let mut values = BTreeMap::new();
    values.insert("id".to_string(), TypedValue::Uuid(id));
    values.insert("name".to_string(), TypedValue::Text("x".to_string()));
    backing.insert("things", values).unwrap();

    caching.query("things", Some(&pred), &[], None, None).unwrap();
    backing.delete("things", &pred).unwrap();
    let hit = caching
        .query("things", Some(&pred), &[], None, None)
        .unwrap();
    assert_eq!(hit.len(), 1, "absent provenance → admitted to cache");
}

#[test]
fn provenance_at_threshold_admitted() {
    let storage = make_storage();
    let backing = storage.row_store();
    let caching = make_caching(backing.clone(), 10_000_000, 1);

    let id = uuid::Uuid::new_v4();
    let pred = id_predicate(id);
    backing
        .insert("things", row_with_provenance(id, "y", 1))
        .unwrap();

    caching.query("things", Some(&pred), &[], None, None).unwrap();
    backing.delete("things", &pred).unwrap();
    let hit = caching
        .query("things", Some(&pred), &[], None, None)
        .unwrap();
    assert_eq!(hit.len(), 1, "level == threshold → admitted");
}

#[test]
fn provenance_above_threshold_rejected() {
    let storage = make_storage();
    let backing = storage.row_store();
    // threshold=0 → only Normal (level 0) admitted; Elevated (level 1) rejected
    let caching = make_caching(backing.clone(), 10_000_000, 0);

    let id = uuid::Uuid::new_v4();
    let pred = id_predicate(id);
    backing
        .insert("things", row_with_provenance(id, "elevated", 1))
        .unwrap();

    caching.query("things", Some(&pred), &[], None, None).unwrap();
    backing.delete("things", &pred).unwrap();

    let miss = caching
        .query("things", Some(&pred), &[], None, None)
        .unwrap();
    assert_eq!(miss.len(), 0, "level > threshold → not cached");
}

#[test]
fn provenance_secret_always_rejected() {
    let storage = make_storage();
    let backing = storage.row_store();
    // Even at maximum threshold=2, Secret (level 3) is always excluded
    let caching = make_caching(backing.clone(), 10_000_000, 2);

    let id = uuid::Uuid::new_v4();
    let pred = id_predicate(id);
    backing
        .insert("things", row_with_provenance(id, "secret", 3))
        .unwrap();

    caching.query("things", Some(&pred), &[], None, None).unwrap();
    backing.delete("things", &pred).unwrap();

    let miss = caching
        .query("things", Some(&pred), &[], None, None)
        .unwrap();
    assert_eq!(miss.len(), 0, "Secret always excluded from cache");
}

#[test]
fn unparseable_provenance_fails_closed() {
    let storage = make_storage();
    let backing = storage.row_store();
    let caching = make_caching(backing.clone(), 10_000_000, 2);

    let id = uuid::Uuid::new_v4();
    let pred = id_predicate(id);

    // TypedValue::Text for provenance is unparseable as Int64 → fail closed
    let mut values = row(id, "bad");
    values.insert(
        "provenance".to_string(),
        TypedValue::Text("not-an-int".to_string()),
    );
    backing.insert("things", values).unwrap();

    caching.query("things", Some(&pred), &[], None, None).unwrap();
    backing.delete("things", &pred).unwrap();

    let miss = caching
        .query("things", Some(&pred), &[], None, None)
        .unwrap();
    assert_eq!(miss.len(), 0, "unparseable provenance → fail closed");
}

#[test]
fn low_bits_outside_sensitivity_field_read_as_normal_admitted() {
    // The gate reads bits 30–35 of the provenance bitmap, not bits [5:4]. A value of
    // 48 in the low bits leaves bits 30–35 as 0 (Normal, ordinal 0), so the row is admitted.
    let storage = make_storage();
    let backing = storage.row_store();
    let caching = make_caching(backing.clone(), 10_000_000, 2);

    let id = uuid::Uuid::new_v4();
    let pred = id_predicate(id);

    // Secret level at bits [5:4], NOT at bits 30–35
    let low_bits_secret = TypedValue::Int(3_i64 << 4); // 48, bits 30–35 = 0 (Normal)
    let mut values = row(id, "low-bits-level");
    values.insert("provenance".to_string(), low_bits_secret);
    backing.insert("things", values).unwrap();

    caching.query("things", Some(&pred), &[], None, None).unwrap();
    backing.delete("things", &pred).unwrap();

    // bits 30–35 are 0 (Normal) → ordinal 0 ≤ threshold 2 → admitted
    let result = caching
        .query("things", Some(&pred), &[], None, None)
        .unwrap();
    assert_eq!(
        result.len(), 1,
        "bits 30–35 are 0 (Normal) when only bits [5:4] carry a level; row must be admitted"
    );
}

#[test]
fn secret_at_correct_bits_always_rejected() {
    // The gate reads the right bit field: Secret raw = 48; at bits 30–35 that is
    // 48_i64 << 30. Must be rejected at any threshold.
    let storage = make_storage();
    let backing = storage.row_store();
    let caching = make_caching(backing.clone(), 10_000_000, 2);

    let id = uuid::Uuid::new_v4();
    let pred = id_predicate(id);

    let correct_secret = TypedValue::Int(48_i64 << 30); // Secret at bits 30–35
    let mut values = row(id, "secret-at-correct-bits");
    values.insert("provenance".to_string(), correct_secret);
    backing.insert("things", values).unwrap();

    caching.query("things", Some(&pred), &[], None, None).unwrap();
    backing.delete("things", &pred).unwrap();

    let result = caching
        .query("things", Some(&pred), &[], None, None)
        .unwrap();
    assert_eq!(
        result.len(), 0,
        "Secret encoded at bits 30–35 must never be admitted to the cache"
    );
}
