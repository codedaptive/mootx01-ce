// codechi:test rit
//! Drop queued outbound entries and held skew records by
//! (application table, row keys), inside the caller's transaction. Names are
//! twinned with the Swift suite.

use super::*;
use persistence_kit::StorageError;

mod support;
use support::*;

// ---- _fed_outbox ----

#[test]
fn drop_by_key_drops_only_the_given_keys() {
    let s = make_storage();
    let (k1, k2, k3) = (key(1), key(2), key(3));
    for (t, k) in [("items", k1), ("items", k2), ("items", k3), ("other", k1)] {
        plant_outbox(&*s, t, &k.to_string());
    }
    let n = drop_committed(&*s, super::fed_outbox_delete_entries, "items", &[k1, k2]);
    assert_eq!(n, 2);
    let mut want = vec![("items".to_string(), k3.to_string()), ("other".to_string(), k1.to_string())];
    want.sort();
    assert_eq!(keys_in(&*s, FED_OUTBOX_TABLE), want);
}

#[test]
fn drop_by_key_rollback_keeps_entries() {
    let s = make_storage();
    let (k1, k2) = (key(1), key(2));
    plant_outbox(&*s, "items", &k1.to_string());
    plant_outbox(&*s, "items", &k2.to_string());
    let before = keys_in(&*s, FED_OUTBOX_TABLE);
    drop_then_fail(&*s, super::fed_outbox_delete_entries, FED_OUTBOX_TABLE, "items", &[k1, k2], 2);
    assert_eq!(keys_in(&*s, FED_OUTBOX_TABLE), before, "a rolled-back drop removes nothing");
}

#[test]
fn drop_by_key_unknown_keys_drop_zero() {
    let s = make_storage();
    plant_outbox(&*s, "items", &key(1).to_string());
    let before = keys_in(&*s, FED_OUTBOX_TABLE);
    assert_eq!(drop_committed(&*s, super::fed_outbox_delete_entries, "items", &[key(9)]), 0);
    assert_eq!(drop_committed(&*s, super::fed_outbox_delete_entries, "items", &[]), 0);
    assert_eq!(keys_in(&*s, FED_OUTBOX_TABLE), before);
}

#[test]
fn drop_by_key_matches_either_spelling() {
    let s = make_storage();
    let k = key(1);
    let upper = k.to_string().to_uppercase();
    assert_ne!(upper, k.to_string(), "the key has hex letters");
    plant_outbox(&*s, "items", &upper);
    assert_eq!(drop_committed(&*s, super::fed_outbox_delete_entries, "items", &[k]), 1);
    assert!(keys_in(&*s, FED_OUTBOX_TABLE).is_empty());
}

#[test]
fn drop_by_key_covers_more_than_one_chunk() {
    // 460 keys are 920 spellings: more than one 900-value IN chunk.
    let s = make_storage();
    let keys: Vec<Uuid> = (1..=460).map(key).collect();
    for k in &keys { plant_outbox(&*s, "items", &k.to_string()); }
    assert_eq!(drop_committed(&*s, super::fed_outbox_delete_entries, "items", &keys), 460);
    assert!(keys_in(&*s, FED_OUTBOX_TABLE).is_empty());
}

#[test]
fn drop_by_key_storage_error_propagates() {
    let s = make_storage();
    plant_outbox(&*s, "items", &key(1).to_string());
    let r = drop_through_refusal(&*s, super::fed_outbox_delete_entries, FED_OUTBOX_TABLE, &[key(1)]);
    assert!(matches!(r, Err(StorageError::ConstraintViolation { ref detail }) if detail == "drop-by-key refused"),
        "the storage error is returned unchanged, got {r:?}");
}

// ---- _fed_pending_skew ----

#[test]
fn skew_drop_by_key_drops_only_the_given_keys() {
    let s = make_storage();
    let (k1, k2) = (key(1), key(2));
    plant_skew(&*s, "items", k1, 1000);
    plant_skew(&*s, "items", k1, 2000);
    plant_skew(&*s, "items", k2, 1000);
    plant_skew(&*s, "other", k1, 1000);
    assert_eq!(keys_in(&*s, FED_PENDING_SKEW_TABLE).len(), 4, "two held entries share (items, K1)");
    let n = drop_committed(&*s, super::fed_pending_skew_delete_entries, "items", &[k1]);
    assert_eq!(n, 2);
    let mut want = vec![("items".to_string(), k2.to_string()), ("other".to_string(), k1.to_string())];
    want.sort();
    assert_eq!(keys_in(&*s, FED_PENDING_SKEW_TABLE), want);
}

#[test]
fn skew_drop_by_key_rollback_keeps_held() {
    let s = make_storage();
    plant_skew(&*s, "items", key(1), 1000);
    plant_skew(&*s, "items", key(2), 1000);
    let before = keys_in(&*s, FED_PENDING_SKEW_TABLE);
    drop_then_fail(&*s, super::fed_pending_skew_delete_entries, FED_PENDING_SKEW_TABLE, "items",
        &[key(1), key(2)], 2);
    assert_eq!(keys_in(&*s, FED_PENDING_SKEW_TABLE), before, "a rolled-back drop removes nothing");
}

#[test]
fn skew_drop_by_key_unknown_keys_drop_zero() {
    let s = make_storage();
    plant_skew(&*s, "items", key(1), 1000);
    let before = keys_in(&*s, FED_PENDING_SKEW_TABLE);
    assert_eq!(drop_committed(&*s, super::fed_pending_skew_delete_entries, "items", &[key(9)]), 0);
    assert_eq!(drop_committed(&*s, super::fed_pending_skew_delete_entries, "items", &[]), 0);
    assert_eq!(keys_in(&*s, FED_PENDING_SKEW_TABLE), before);
}

#[test]
fn skew_drop_by_key_matches_either_spelling() {
    let s = make_storage();
    let k = key(1);
    let upper = k.to_string().to_uppercase();
    assert_ne!(upper, k.to_string(), "the key has hex letters");
    plant_skew_raw(&*s, "items", &upper);
    assert_eq!(drop_committed(&*s, super::fed_pending_skew_delete_entries, "items", &[k]), 1);
    assert!(keys_in(&*s, FED_PENDING_SKEW_TABLE).is_empty());
}

#[test]
fn skew_drop_by_key_storage_error_propagates() {
    let s = make_storage();
    plant_skew(&*s, "items", key(1), 1000);
    let r = drop_through_refusal(&*s, super::fed_pending_skew_delete_entries, FED_PENDING_SKEW_TABLE, &[key(1)]);
    assert!(matches!(r, Err(StorageError::ConstraintViolation { ref detail }) if detail == "drop-by-key refused"),
        "the storage error is returned unchanged, got {r:?}");
}
