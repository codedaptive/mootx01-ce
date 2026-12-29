// codechi:test rit
// budget_and_revoke_tests.rs — GrantStore unit tests of the budget debit, the
// native timestamp writes and revocation-time parsing.

use uuid::Uuid;
use persistence_kit::predicate::StoragePredicate;
use persistence_kit::types::{Column, TypedValue};

use super::super::grant::{CustodyMode, DecayPolicy, GrantLifetime};
use super::test_support::{make_grant, make_storage};
use super::{GrantStore, GrantStoreError};

#[test]
fn debit_budget_persists_to_storage() {
    let storage = make_storage();
    let store = GrantStore::new(storage).expect("store init");
    let mut grant = make_grant(GrantLifetime::Permanent);
    grant.inference_remaining_budget = 1.0;
    let id = grant.id;
    store.insert(&grant).expect("insert");

    let pre = store.debit_budget(id, 0.01).expect("debit");
    assert!((pre - 1.0).abs() < 1e-9, "pre-debit must be 1.0");

    // Re-read from storage to verify persistence.
    let sg = store.get(id).expect("get ok").expect("present");
    let expected = 1.0 - 0.01;
    assert!(
        (sg.grant.inference_remaining_budget - expected).abs() < 1e-9,
        "budget after debit must be {expected}, got {}",
        sg.grant.inference_remaining_budget
    );
}

#[test]
fn debit_budget_clamps_at_zero() {
    let storage = make_storage();
    let store = GrantStore::new(storage).expect("store init");
    let mut grant = make_grant(GrantLifetime::Permanent);
    grant.inference_remaining_budget = 0.005;
    let id = grant.id;
    store.insert(&grant).expect("insert");

    store.debit_budget(id, 1.0).expect("debit");
    let sg = store.get(id).expect("get ok").expect("present");
    assert!(
        sg.grant.inference_remaining_budget >= 0.0,
        "budget must not go negative"
    );
    assert!(
        sg.grant.inference_remaining_budget.abs() < 1e-9,
        "budget after over-debit must be 0.0, got {}",
        sg.grant.inference_remaining_budget
    );
}

/// The writer stores native timestamps: `issued_at`, `decay_started_at`
/// and `revoked_at` read back from storage as `TypedValue::Timestamp`
/// with the millisecond `epoch_millis_from_secs` gives. PostgreSQL's
/// TIMESTAMPTZ columns take native values, not text.
#[test]
fn writer_stores_native_millisecond_timestamps() {
    let storage = make_storage();
    let store = GrantStore::new(storage.clone()).expect("store init");
    let mut grant = make_grant(GrantLifetime::Permanent);
    grant.issued_at = 1_780_272_000.123;
    grant.custody_mode = CustodyMode::TimeAging(DecayPolicy {
        half_life_seconds: 60,
        started_at: 1_780_272_001.5,
        floor: 1,
    });
    let id = grant.id;
    store.insert(&grant).expect("insert");
    store.revoke_at_unix(id, 1_780_272_002.25).expect("revoke");
    let pred = StoragePredicate::Eq(Column::new("grants", "id"), TypedValue::Text(id.to_string()));
    let rows = storage.row_store().query("grants", Some(&pred), &[], None, None).expect("query");
    assert_eq!(rows[0].get("issued_at"), Some(&TypedValue::Timestamp(1_780_272_000_123)));
    assert_eq!(rows[0].get("decay_started_at"), Some(&TypedValue::Timestamp(1_780_272_001_500)));
    assert_eq!(rows[0].get("revoked_at"), Some(&TypedValue::Timestamp(1_780_272_002_250)));
    let sg = store.get(id).expect("get").expect("present");
    assert_eq!(sg.revoked_at, Some(1_780_272_002.25));
}

/// `revoke` reads its text through the codec, whole-second and
/// millisecond forms alike, and refuses text it cannot read without
/// writing anything: the grant stays live.
#[test]
fn revoke_parses_through_the_codec_and_refuses_unreadable_text() {
    let storage = make_storage();
    let store = GrantStore::new(storage).expect("store init");
    let grant = make_grant(GrantLifetime::Permanent);
    let id = grant.id;
    store.insert(&grant).expect("insert");
    for bad in ["", "yesterday", "1780272000", "2026-13-01T00:00:00Z"] {
        assert_eq!(
            store.revoke(id, bad),
            Err(GrantStoreError::InvalidRevocationTime { text: bad.to_string() }),
            "{bad:?}"
        );
    }
    assert!(store.get(id).unwrap().unwrap().revoked_at.is_none(), "a refused revoke writes nothing");
    assert_eq!(store.revoke(Uuid::new_v4(), "2026-06-01T00:00:05Z"), Ok(false), "an absent grant writes nothing");
    assert_eq!(store.revoke(id, "2026-06-01T00:00:05Z"), Ok(true), "whole-second form, written");
    assert_eq!(store.get(id).unwrap().unwrap().revoked_at, Some(1_780_272_005.0));
    // A second revoke keeps the first instant (the write matches only a
    // NULL `revoked_at`), so the millisecond form is read on a fresh grant.
    assert_eq!(store.revoke(id, "2026-06-01T00:00:06.500Z"), Ok(false), "second revoke writes nothing");
    assert_eq!(store.get(id).unwrap().unwrap().revoked_at, Some(1_780_272_005.0));
    let other = make_grant(GrantLifetime::Permanent);
    store.insert(&other).expect("insert");
    store.revoke(other.id, "2026-06-01T00:00:06.500Z").expect("millisecond form");
    assert_eq!(store.get(other.id).unwrap().unwrap().revoked_at, Some(1_780_272_006.5));
}
