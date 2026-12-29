// codechi:test zit
use super::support::{
    accepted_drawer, adjective_state_raw, assert_reanchor_writes_one_mutate,
    audit_event_count, basic_capture, contested_drawer, make_estate, pending_drawer,
};
use crate::adjectives::State;
use crate::error::LocusKitError;
use crate::estate_types::LatticeAnchor;

// -----------------------------------------------------------------------
// reanchor on a Pending, Contested or Accepted drawer
//
// The Mutate gate is a self-loop on these states (row_state.rs), so the
// reanchor is admitted and writes one `mutate` audit row. Placement is the
// only thing that changes; the three bitmaps stay as they were.
// -----------------------------------------------------------------------

/// A reanchor of a Pending drawer succeeds and keeps all three bitmaps. The
/// drawer is Pending before and after, and the audit trail gains one `mutate`.
#[test]
fn reanchor_on_pending_drawer_keeps_bitmaps_and_writes_one_mutate() {
    let estate = make_estate();
    let id = pending_drawer(&estate);
    assert_eq!(adjective_state_raw(&estate, &id), State::Pending.raw_value(), "seeded Pending");
    assert_reanchor_writes_one_mutate(&estate, &id, "pending-moved");
    assert_eq!(adjective_state_raw(&estate, &id), State::Pending.raw_value(), "still Pending");
}

/// A reanchor of a Contested drawer succeeds and keeps all three bitmaps. The
/// drawer is Contested before and after, and the audit trail gains one `mutate`.
#[test]
fn reanchor_on_contested_drawer_keeps_bitmaps_and_writes_one_mutate() {
    let estate = make_estate();
    let id = contested_drawer(&estate);
    assert_eq!(adjective_state_raw(&estate, &id), State::Contested.raw_value(), "seeded Contested");
    assert_reanchor_writes_one_mutate(&estate, &id, "contested-moved");
    assert_eq!(adjective_state_raw(&estate, &id), State::Contested.raw_value(), "still Contested");
}

/// A reanchor of an Accepted drawer succeeds and keeps all three bitmaps. The
/// drawer is Accepted before and after, and the audit trail gains one `mutate`.
#[test]
fn reanchor_on_accepted_drawer_keeps_bitmaps_and_writes_one_mutate() {
    let estate = make_estate();
    let id = accepted_drawer(&estate);
    assert_eq!(adjective_state_raw(&estate, &id), State::Accepted.raw_value(), "seeded Accepted");
    assert_reanchor_writes_one_mutate(&estate, &id, "accepted-moved");
    assert_eq!(adjective_state_raw(&estate, &id), State::Accepted.raw_value(), "still Accepted");
}

/// A withdrawn drawer: the gate refuses `Mutate` on Withdrawn, so `Estate::reanchor_at`
/// returns `InvalidContent` with the "reanchor rejected by gate: " prefix and writes
/// nothing. The UDC anchor, the three bitmaps and the audit count are all unchanged.
#[test]
fn reanchor_on_withdrawn_drawer_is_refused_and_writes_nothing() {
    let estate = make_estate();
    let id = basic_capture(&estate, "withdrawn target", "study", "000").id;
    estate.withdraw(&id, None, 1_700_000_002).unwrap();
    let before = estate.store.get_drawer(&id).unwrap().unwrap();
    assert_eq!(adjective_state_raw(&estate, &id), State::Withdrawn.raw_value(), "fixture: drawer is withdrawn");
    let count_before = audit_event_count(estate.store.as_ref(), &id);

    match estate.reanchor_at(&id, None, None, Some(LatticeAnchor::udc("003.000")), 1_700_000_500) {
        Err(LocusKitError::InvalidContent(message)) => {
            assert!(message.starts_with("reanchor rejected by gate: "), "{message}");
        }
        Ok(()) => panic!("reanchor on a withdrawn drawer must be refused by the gate"),
        Err(other) => panic!("expected InvalidContent, got {other:?}"),
    }

    let after = estate.store.get_drawer(&id).unwrap().unwrap();
    assert_eq!(after.udc_code, "000", "udc anchor moved");
    assert_eq!(after.adjective_bitmap, before.adjective_bitmap, "adjective bitmap moved");
    assert_eq!(after.operational_bitmap, before.operational_bitmap, "operational bitmap moved");
    assert_eq!(after.provenance, before.provenance, "provenance bitmap moved");
    assert_eq!(audit_event_count(estate.store.as_ref(), &id), count_before, "audit row count");
}
