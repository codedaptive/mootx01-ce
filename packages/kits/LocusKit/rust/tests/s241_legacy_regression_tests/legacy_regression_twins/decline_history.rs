// codechi:test zit
//! The decline history the policy receives: an unprefixed label carries no tier, and
//! rows arrive in `filedAt` order.

use super::super::support::{NOW, WITHDRAWN_RAW, LEGACY_REPLAY, BACKENDS, open, seed_on_pair, describe};
use super::support::{UNPREFIXED_CALLS, ORDER_CALLS, record_unprefixed, record_order, swift_request, seed_withdrawn_at};

/// A label with no known tier prefix reaches the policy once, with its full label and
/// no tier: never a sentinel tier, and never dropped from the history.
#[test]
fn unprefixed_history_label_carries_no_tier() {
    let label = "earlier note with no tier prefix";
    let mut failures = Vec::new();
    for backend in BACKENDS {
        let fixture = open(backend);
        UNPREFIXED_CALLS.lock().unwrap().clear();
        seed_on_pair(&fixture, label, WITHDRAWN_RAW, false);
        let selected = swift_request(&fixture, LEGACY_REPLAY, record_unprefixed);
        let outcome = fixture.store.atomic_file_conflict_proposal(&selected, NOW + 1).unwrap();
        if describe(&outcome) != "created" {
            failures.push(format!("{backend:?}: the policy allows the filing, got {}", describe(&outcome)));
        }
        let calls = UNPREFIXED_CALLS.lock().unwrap().clone();
        if calls != vec![vec![(None::<u8>, label.to_owned())]] {
            failures.push(format!("{backend:?}: the policy is consulted once with the label and no tier, got {calls:?}"));
        }
    }
    assert!(failures.is_empty(), "unprefixed history mismatches:\n{}", failures.join("\n"));
}

/// Decline history reaches the policy in ascending `filedAt` order. The later row is
/// inserted first and carries the smaller id, so insertion and id order both oppose time.
#[test]
fn decline_history_is_filed_at_ordered() {
    let early = "tier1:early withdrawn note";
    let late = "tier1:late withdrawn note";
    let mut failures = Vec::new();
    for backend in BACKENDS {
        let fixture = open(backend);
        ORDER_CALLS.lock().unwrap().clear();
        seed_withdrawn_at(&fixture, "legacy-a-late", late, NOW + 10_000);
        seed_withdrawn_at(&fixture, "legacy-z-early", early, NOW + 5_000);
        let selected = swift_request(&fixture, LEGACY_REPLAY, record_order);
        fixture.store.atomic_file_conflict_proposal(&selected, NOW + 1).unwrap();
        let calls = ORDER_CALLS.lock().unwrap().clone();
        let labels: Vec<&str> = calls.first().into_iter().flatten().map(|(_, label)| label.as_str()).collect();
        if labels != [early, late] {
            failures.push(format!("{backend:?}: decline history must be early then late, got {labels:?}"));
        }
    }
    assert!(failures.is_empty(), "decline history order mismatches:\n{}", failures.join("\n"));
}
