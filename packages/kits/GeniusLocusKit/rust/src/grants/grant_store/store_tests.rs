// codechi:test rit
// store_tests.rs — GrantStore unit tests: insert and get, duplicate id
// spellings, the revoke race, active filtering and JSON round trips.
// Over 150 lines: the unit tests of `GrantStore`; the conversion splits a test file only past 300 lines.

use std::collections::BTreeMap;
use std::sync::Arc;
use uuid::Uuid;
use persistence_kit::predicate::StoragePredicate;
use persistence_kit::storage::Storage;
use persistence_kit::types::{Column, TypedValue};
use substrate_types::epoch_millis::epoch_millis_from_secs;

use super::super::grant::{GrantLifetime, GrantScope};
use super::count_rendezvous::CountRendezvous;
use super::rendezvous_count_storage::RendezvousCountStorage;
use super::test_support::{make_grant, make_storage};
use super::GrantStore;

/// A grant held under both spellings of its id reads as its stricter copy,
/// and a debit never raises a copy's budget.
#[test]
fn a_grant_in_both_spellings_reads_as_its_stricter_copy() {
    let storage = make_storage();
    let store = GrantStore::new(Arc::clone(&storage)).unwrap();
    let mut grant = make_grant(GrantLifetime::Permanent);
    grant.id = Uuid::parse_str("4a4b4c4d-0000-4000-8000-00000000000a").unwrap();
    grant.inference_remaining_budget = 10.0;
    store.insert(&grant).unwrap();
    let lower = grant.id.to_string();
    let exact = |text: &str| StoragePredicate::Eq(Column::new("grants", "id"), TypedValue::Text(text.to_string()));
    let mut copy = storage.row_store().query("grants", Some(&exact(&lower)), &[], None, None).unwrap()
        .into_iter().next().expect("the Rust copy").values;
    // The lowercase-id copy holds 10; the uppercase-id copy holds 100.
    copy.insert("id".to_string(), TypedValue::Text(lower.to_uppercase()));
    copy.insert("inference_budget".to_string(), TypedValue::Float(100.0));
    storage.row_store().insert("grants", copy).unwrap();

    assert_eq!(store.get(grant.id).unwrap().unwrap().grant.inference_remaining_budget, 10.0, "the smaller budget");
    assert_eq!(store.debit_budget(grant.id, 1.0).unwrap(), 10.0);
    let budgets: Vec<f64> = storage
        .row_store()
        .query("grants", Some(&locus_kit::id_binding::id_eq(Column::new("grants", "id"), &grant.id)), &[], None, None)
        .unwrap()
        .iter()
        .map(|r| match r.get("inference_budget") { Some(TypedValue::Float(f)) => *f, _ => -1.0 })
        .collect();
    assert_eq!(budgets, vec![9.0, 9.0], "every copy debited from the smaller budget, none raised");

    // Revoking only the uppercase-id copy revokes the grant.
    let mut revoked = BTreeMap::new();
    revoked.insert("revoked_at".to_string(), TypedValue::Timestamp(1_780_272_100_000));
    storage.row_store().update("grants", revoked, &exact(&lower.to_uppercase())).unwrap();
    assert!(store.get(grant.id).unwrap().unwrap().revoked_at.is_some(), "a revoked copy wins");
}

/// The race made certain: every `grants` count, once read, waits until
/// two have been read, so two revokes (separate store instances on one database, on
/// two threads) that decided from a count taken before the write would
/// both see the row pending and both report a write. The revoke decides
/// from its update's own count, takes no count, and only one call
/// reports a write.
#[test]
fn two_revokes_that_both_see_the_pending_row_report_one_write() {
    let inner = make_storage();
    let grant = make_grant(GrantLifetime::Permanent);
    GrantStore::new(Arc::clone(&inner)).expect("store init").insert(&grant).expect("insert");
    let rendezvous = Arc::new(CountRendezvous {
        parties: 2,
        state: std::sync::Mutex::new(0),
        cv: std::sync::Condvar::new(),
    });
    let racing: Arc<dyn Storage> = Arc::new(RendezvousCountStorage {
        inner: Arc::clone(&inner),
        rendezvous,
    });
    let handles: Vec<_> = (0..2)
        .map(|i| {
            let store = GrantStore::new(Arc::clone(&racing)).expect("store init");
            let id = grant.id;
            std::thread::spawn(move || {
                store.revoke_at_unix(id, 1_780_272_100.0 + i as f64).expect("revoke")
            })
        })
        .collect();
    let wrote: Vec<bool> = handles.into_iter().map(|h| h.join().expect("join")).collect();
    assert_eq!(wrote.iter().filter(|w| **w).count(), 1, "wrote {wrote:?}");
}

#[test]
fn new_opens_schema_and_inserts_grant() {
    let storage = make_storage();
    let store = GrantStore::new(storage).expect("store init");
    let grant = make_grant(GrantLifetime::Permanent);
    let id = grant.id;
    store.insert(&grant).expect("insert");
    let sg = store.get(id).expect("get ok").expect("grant present");
    assert_eq!(sg.grant.id, id);
    assert!(sg.revoked_at.is_none());
}

#[test]
fn active_excludes_revoked() {
    let storage = make_storage();
    let store = GrantStore::new(storage).expect("store init");
    let grant = make_grant(GrantLifetime::Permanent);
    let id = grant.id;
    let issued_at = grant.issued_at;
    store.insert(&grant).expect("insert");
    // Revoke using an ISO-8601 time after issuance.
    let revoke_time = persistence_kit::timestamp::format_iso8601(epoch_millis_from_secs(issued_at + 100.0));
    store.revoke(id, &revoke_time).expect("revoke");
    let active = store.active(issued_at + 200.0).expect("active");
    assert!(active.is_empty(), "revoked grant must not appear in active");
}

#[test]
fn active_excludes_expired() {
    let storage = make_storage();
    let store = GrantStore::new(storage).expect("store init");
    // Until deadline = issued_at + 100 Unix epoch seconds.
    let grant = make_grant(GrantLifetime::Until(1_780_272_100.0));
    let issued_at = grant.issued_at;
    store.insert(&grant).expect("insert");
    // Before expiry: active.
    let active_before = store.active(issued_at + 50.0).expect("active before");
    assert_eq!(active_before.len(), 1, "grant should be active before expiry");
    // After expiry: not active.
    let active_after = store.active(issued_at + 200.0).expect("active after");
    assert!(active_after.is_empty(), "grant must not be active after expiry");
}

#[test]
fn scope_and_lifetime_round_trip_through_json() {
    let storage = make_storage();
    let store = GrantStore::new(storage).expect("store init");
    let mut grant = make_grant(GrantLifetime::DecayWindow { seconds: 3600 });
    grant.scope = GrantScope::Wing("study".to_string());
    let id = grant.id;
    store.insert(&grant).expect("insert");

    let sg = store.get(id).expect("get ok").expect("present");
    assert_eq!(sg.grant.scope, GrantScope::Wing("study".to_string()), "scope round-trips");
    assert_eq!(
        sg.grant.lifetime,
        GrantLifetime::DecayWindow { seconds: 3600 },
        "lifetime round-trips"
    );
}

#[test]
fn unix_epoch_grant_round_trips_through_storage() {
    // A grant issued at a known Unix instant must persist and reload
    // with the same issued_at value.
    let storage = make_storage();
    let store = GrantStore::new(storage).expect("store init");
    // 2026-06-01T00:00:00Z in Unix epoch seconds.
    let unix_issued_at = 1_780_272_000.0_f64;
    let mut grant = make_grant(GrantLifetime::Permanent);
    grant.issued_at = unix_issued_at;
    let id = grant.id;
    store.insert(&grant).expect("insert");
    let sg = store.get(id).expect("get ok").expect("grant present");
    assert!(
        (sg.grant.issued_at - unix_issued_at).abs() < 1.0,
        "issued_at must round-trip through storage; expected ~{unix_issued_at}, got {}",
        sg.grant.issued_at
    );
}
