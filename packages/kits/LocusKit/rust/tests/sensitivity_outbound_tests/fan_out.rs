// codechi:test rit
//! S-290 fan-out: a retraction reaches every live drawers subscription, and only the drawers stream.

use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::sensitivity_filtered_storage::SensitivityFilteredStorage;
use locus_kit::sensitivity_filtered_storage::SensitivityRetractionError;
use persistence_kit::*;
use uuid::Uuid;

use super::support::*;

// MARK: - Fan-out (S-290)

#[test]
fn a_retraction_reaches_every_live_drawers_subscription() {
    let f = fixture(None);
    let key = Uuid::new_v4();
    store(&f.inner, "drawers", key, Some(RESTRICTED));
    let ceiling = SensitivityFilteredStorage::new(f.storage.clone(), AdjectiveSensitivity::Secret, crate::support::fixed_clock::fixed_clock());
    let (_a, _b) = (f.observer.feed("drawers"), f.observer.feed("drawers"));
    let inserts = ceiling.observer().observe("drawers", events(&[StorageEvent::Insert])).expect("observe");
    let updates = ceiling.observer().observe("drawers", events(&[StorageEvent::Update, StorageEvent::Delete])).expect("observe");
    assert_eq!(ceiling.retract_and_lower_ceiling(AdjectiveSensitivity::Elevated, &["drawers"]), Ok(()), "retracted");
    for (output, label) in [(&inserts, "the insert-only subscription"), (&updates, "the update and delete subscription")] {
        assert_tombstone(&next(output, label), "drawers", key, label);
        quiet(output, label);
    }
}

#[test]
fn a_retraction_raised_before_any_drawers_subscription_is_held_for_the_first() {
    let f = fixture(None);
    let (drawer, fact, later) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    store(&f.inner, "drawers", drawer, Some(RESTRICTED));
    store(&f.inner, "kg_facts", fact, Some(RESTRICTED));
    let ceiling = SensitivityFilteredStorage::new(f.storage.clone(), AdjectiveSensitivity::Secret, crate::support::fixed_clock::fixed_clock());
    assert_eq!(ceiling.retract_and_lower_ceiling(AdjectiveSensitivity::Elevated, &["drawers"]), Ok(()), "held, not refused");
    assert_eq!(ceiling.retract_and_lower_ceiling(AdjectiveSensitivity::Elevated, &["kg_facts"]), Ok(()), "held, not refused");
    let upstream = f.observer.feed("drawers");
    let sent = change("drawers", StorageEvent::Insert, later, Some(row(later, Some(0))));
    upstream.send(sent.clone()).expect("seed the upstream");
    let first = ceiling.observer().observe("drawers", every_event()).expect("observe");
    assert_tombstone(&next(&first, "first held"), "drawers", drawer, "first held");
    assert_tombstone(&next(&first, "second held"), "kg_facts", fact, "second held");
    assert_unchanged(&next(&first, "the upstream event after the held ones"), &sent, "the upstream event after the held ones");
    quiet(&first, "the first subscription after the flush");
    drop(f.observer.feed("drawers"));
    let second = ceiling.observer().observe("drawers", every_event()).expect("observe");
    assert!(drain(&second, "the second subscription").is_empty(), "the held tombstones went to the first subscription only");
}

#[test]
fn a_retraction_after_every_drawers_subscription_ended_is_refused_as_stream_terminated() {
    // The upstream ended.
    let f = fixture(None);
    let key = Uuid::new_v4();
    store(&f.inner, "drawers", key, Some(RESTRICTED));
    let ceiling = SensitivityFilteredStorage::new(f.storage.clone(), AdjectiveSensitivity::Secret, crate::support::fixed_clock::fixed_clock());
    drop(f.observer.feed("drawers"));
    let output = ceiling.observer().observe("drawers", every_event()).expect("observe");
    assert!(drain(&output, "the ended subscription").is_empty(), "the ended subscription carried nothing");
    assert_eq!(ceiling.retract_and_lower_ceiling(AdjectiveSensitivity::Elevated, &["drawers"]),
               Err(SensitivityRetractionError::StreamTerminated { table: "drawers".into(), row_key: key }),
               "upstream ended: refused as stream terminated");
    assert_eq!(ceiling.sync_ceiling(), AdjectiveSensitivity::Elevated, "upstream ended: the ceiling stays lowered");

    // The consumer went away while its upstream was live.
    let f = fixture(None);
    store(&f.inner, "drawers", key, Some(RESTRICTED));
    let ceiling = SensitivityFilteredStorage::new(f.storage.clone(), AdjectiveSensitivity::Secret, crate::support::fixed_clock::fixed_clock());
    let _upstream = f.observer.feed("drawers");
    drop(ceiling.observer().observe("drawers", every_event()).expect("observe"));
    assert_eq!(ceiling.retract_and_lower_ceiling(AdjectiveSensitivity::Elevated, &["drawers"]),
               Err(SensitivityRetractionError::StreamTerminated { table: "drawers".into(), row_key: key }),
               "consumer gone: refused as stream terminated");
}

#[test]
fn a_drawers_subscription_whose_upstream_ends_finishes_and_is_deregistered() {
    let f = fixture(None);
    let (key, seen) = (Uuid::new_v4(), Uuid::new_v4());
    store(&f.inner, "drawers", key, Some(RESTRICTED));
    let ceiling = SensitivityFilteredStorage::new(f.storage.clone(), AdjectiveSensitivity::Secret, crate::support::fixed_clock::fixed_clock());
    let ending = f.observer.feed("drawers");
    let sent = change("drawers", StorageEvent::Insert, seen, Some(row(seen, Some(0))));
    ending.send(sent.clone()).expect("seed the upstream");
    drop(ending);
    let _live = f.observer.feed("drawers");
    let finished = ceiling.observer().observe("drawers", every_event()).expect("observe");
    let live = ceiling.observer().observe("drawers", every_event()).expect("observe");
    let received = drain(&finished, "the subscription whose upstream ended");
    assert_eq!(received.len(), 1, "the ended subscription delivered its upstream event, then finished");
    assert_unchanged(&received[0], &sent, "the ended subscription's event");
    assert_eq!(ceiling.retract_and_lower_ceiling(AdjectiveSensitivity::Elevated, &["drawers"]), Ok(()),
               "the live subscription takes the retraction");
    assert_tombstone(&next(&live, "the live subscription"), "drawers", key, "the live subscription");
}

#[test]
fn a_retraction_rides_the_drawers_stream_only() {
    let f = fixture(None);
    let fact = Uuid::new_v4();
    store(&f.inner, "kg_facts", fact, Some(RESTRICTED));
    let ceiling = SensitivityFilteredStorage::new(f.storage.clone(), AdjectiveSensitivity::Secret, crate::support::fixed_clock::fixed_clock());
    let _upstreams = [f.observer.feed("kg_facts"), f.observer.feed("tunnels"), f.observer.feed("drawers")];
    let facts = ceiling.observer().observe("kg_facts", every_event()).expect("observe");
    let tunnels = ceiling.observer().observe("tunnels", every_event()).expect("observe");
    let drawers = ceiling.observer().observe("drawers", every_event()).expect("observe");
    assert_eq!(ceiling.retract_and_lower_ceiling(AdjectiveSensitivity::Elevated, &["kg_facts"]), Ok(()), "retracted");
    assert_tombstone(&next(&drawers, "the drawers subscription"), "kg_facts", fact, "the drawers subscription");
    quiet(&facts, "the kg_facts subscription gets no retraction");
    quiet(&tunnels, "the tunnels subscription gets no retraction");
}
