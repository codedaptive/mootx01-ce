// codechi:test rit
//! Which ceiling changes emit tombstones: per event, a 300-row retraction, a lower with nothing above, a raise.

use std::collections::HashSet;
use std::sync::Arc;
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::sensitivity_filtered_storage::SensitivityFilteredStorage;
use persistence_kit::*;
use uuid::Uuid;

use super::support::*;

#[test]
fn the_filtered_observer_reads_the_lowered_ceiling_per_event() {
    let f = fixture(None);
    let ceiling = SensitivityFilteredStorage::new(f.storage.clone(), AdjectiveSensitivity::Secret, crate::support::fixed_clock::fixed_clock());
    let upstream = f.observer.feed("drawers");
    let output = ceiling.observer().observe("drawers", every_event()).expect("observe");
    assert_eq!(ceiling.retract_and_lower_ceiling(AdjectiveSensitivity::Elevated, &[]), Ok(()), "lowered");
    let (above, below) = (Uuid::new_v4(), Uuid::new_v4());
    upstream.send(change("drawers", StorageEvent::Update, above, Some(row(above, Some(RESTRICTED))))).expect("send update");
    let sent = change("drawers", StorageEvent::Insert, below, Some(row(below, Some(ELEVATED))));
    upstream.send(sent.clone()).expect("send insert");
    assert_tombstone(&next(&output, "restricted update"), "drawers", above, "restricted update");
    assert_unchanged(&next(&output, "elevated insert"), &sent, "elevated insert");
}

#[test]
fn a_retraction_delivers_every_tombstone_for_300_rows() {
    let ids: HashSet<Uuid> = (1..=300).map(Uuid::from_u128).collect();
    let rows = ids.iter().map(|key| StorageRow::new(row(*key, Some(RESTRICTED)))).collect();
    let rows: Arc<dyn RowStore> = Arc::new(HeldRows { table: "drawers".into(), rows });
    let f = fixture(Some(rows));
    let ceiling = SensitivityFilteredStorage::new(f.storage.clone(), AdjectiveSensitivity::Secret, crate::support::fixed_clock::fixed_clock());
    let _upstream = f.observer.feed("drawers");
    let output = ceiling.observer().observe("drawers", every_event()).expect("observe");
    // Receive only after the scan, so the output must retain the whole batch.
    assert_eq!(ceiling.retract_and_lower_ceiling(AdjectiveSensitivity::Elevated, &["drawers"]), Ok(()), "retracted");
    let mut received = HashSet::new();
    for _ in 0..300 {
        let tombstone = next(&output, "retraction");
        let key = tombstone.row_key.expect("tombstone key");
        assert_tombstone(&tombstone, "drawers", key, "retraction");
        received.insert(key);
    }
    assert_eq!(received, ids, "every held row is retracted");
    quiet(&output, "no 301st tombstone");
}

#[test]
fn lowering_with_no_row_above_the_new_ceiling_emits_no_tombstone() {
    let f = fixture(None);
    store(&f.inner, "drawers", Uuid::new_v4(), Some(ELEVATED));
    store(&f.inner, "drawers", Uuid::new_v4(), Some(0));
    let ceiling = SensitivityFilteredStorage::new(f.storage.clone(), AdjectiveSensitivity::Secret, crate::support::fixed_clock::fixed_clock());
    let upstream = f.observer.feed("drawers");
    let output = ceiling.observer().observe("drawers", every_event()).expect("observe");
    assert_eq!(ceiling.retract_and_lower_ceiling(AdjectiveSensitivity::Elevated, &["drawers"]), Ok(()), "lowered");
    assert_eq!(ceiling.sync_ceiling(), AdjectiveSensitivity::Elevated, "the ceiling is elevated");
    let key = Uuid::new_v4();
    let sentinel = change("drawers", StorageEvent::Insert, key, Some(row(key, Some(0))));
    // Hub delivery happens inside the completed retract call, so any
    // retraction tombstone would precede this sentinel in the output.
    upstream.send(sentinel.clone()).expect("send sentinel");
    assert_unchanged(&next(&output, "first change"), &sentinel, "no tombstone precedes the sentinel");
}

#[test]
fn raising_the_ceiling_updates_it_and_emits_no_tombstone() {
    let f = fixture(None);
    store(&f.inner, "drawers", Uuid::new_v4(), Some(RESTRICTED));
    // Start below Restricted so this call exercises a raise, not a lower.
    let ceiling = SensitivityFilteredStorage::new(f.storage.clone(), AdjectiveSensitivity::Normal, crate::support::fixed_clock::fixed_clock());
    assert_eq!(ceiling.sync_ceiling(), AdjectiveSensitivity::Normal, "the initial ceiling is normal");
    let upstream = f.observer.feed("drawers");
    let output = ceiling.observer().observe("drawers", every_event()).expect("observe");
    assert_eq!(ceiling.retract_and_lower_ceiling(AdjectiveSensitivity::Restricted, &["drawers"]), Ok(()), "raised");
    assert_eq!(ceiling.sync_ceiling(), AdjectiveSensitivity::Restricted, "the ceiling is restricted");
    let key = Uuid::new_v4();
    let sentinel = change("drawers", StorageEvent::Insert, key, Some(row(key, Some(0))));
    // Hub delivery happens inside the completed retract call, so any
    // retraction tombstone would precede this sentinel in the output.
    upstream.send(sentinel.clone()).expect("send sentinel");
    assert_unchanged(&next(&output, "first change"), &sentinel, "no tombstone precedes the sentinel");
}
