// codechi:test rit
//! Audit-clock refusal vectors, paired by name with the Swift verb tests.

use crate::support::{anchor, assert_refused, capture, fingerprint, populated, snapshot, ESTATE};
use substrate_lib::verbs::{LatticeAnchor, MutationKind, NounType, RowId, Substrate, SubstrateError};
use substrate_types::hlc::{HLCError, HLC};

#[test]
fn capture_refused_at_top_clock_leaves_substrate_unchanged() {
    let (mut s, _, _) = populated();
    assert_refused(&mut s, capture);
}

#[test]
fn capture_after_refusal_gets_sequence_zero_id() {
    let mut s = Substrate::new(ESTATE, HLC::new(i64::MAX, i32::MAX, 1));
    let before = snapshot(&s);
    assert_eq!(capture(&mut s), Err(SubstrateError::CounterExhausted(HLCError::CounterExhausted)));
    assert_eq!(snapshot(&s), before);
    s.hlc = HLC::new(1, 0, 1);
    assert_eq!(capture(&mut s), Ok(RowId(0x0123_4567_89ab_cdef_0000_0000_0000_0000)));
}

#[test]
fn learn_refused_at_top_clock_leaves_substrate_unchanged() {
    let (mut s, _, _) = populated();
    assert_refused(&mut s, |s| s.learn(0, 7, 9, anchor(), fingerprint(), "actor", 0.0));
}

#[test]
fn propose_refused_at_top_clock_leaves_substrate_unchanged() {
    let (mut s, _, _) = populated();
    assert_refused(&mut s, |s| s.propose(1, 7, 9, anchor(), fingerprint(), "actor", 0.0));
}

#[test]
fn associate_refused_at_top_clock_leaves_substrate_unchanged() {
    let (mut s, drawer, proposal) = populated();
    assert_refused(&mut s, |s| s.associate(drawer, proposal, 0, 1.0, 0, 7, 9,
        anchor(), fingerprint(), "actor", 0.0));
}

#[test]
fn reanchor_refused_at_top_clock_leaves_substrate_unchanged() {
    let (mut s, drawer, _) = populated();
    assert_refused(&mut s, |s| s.reanchor(drawer, LatticeAnchor::new(42, 7), "actor", 0.0));
}

#[test]
fn mutate_refused_at_top_clock_leaves_substrate_unchanged() {
    let (mut s, _, proposal) = populated();
    assert_refused(&mut s, |s| s.mutate(proposal, MutationKind::Confirm, 3 | (3 << 18),
        Some(1), Some(2), "actor", 0.0));
}

#[test]
fn withdraw_refused_at_top_clock_leaves_substrate_unchanged() {
    let (mut s, drawer, _) = populated();
    assert_refused(&mut s, |s| s.withdraw(drawer, "actor", 0.0));
}

#[test]
fn expunge_refused_at_top_clock_leaves_substrate_unchanged() {
    let (mut s, drawer, _) = populated();
    assert_refused(&mut s, |s| s.expunge(drawer, "reason", "actor", 0.0));
}

#[test]
fn precondition_error_wins_over_clock_refusal() {
    let (mut s, _, _) = populated();
    s.hlc = HLC::new(i64::MAX, i32::MAX, 1);
    let before = snapshot(&s);
    assert_eq!(s.capture(NounType::Drawer, 0, 0, 0, LatticeAnchor::new(0, 0),
        fingerprint(), None, None, "actor", 0.0), Err(SubstrateError::MissingLatticeAnchor));
    assert_eq!(snapshot(&s), before);
    assert_eq!(s.reanchor(RowId(99), anchor(), "actor", 0.0), Err(SubstrateError::RowNotFound(RowId(99))));
    assert_eq!(snapshot(&s), before);
}

#[test]
fn last_stamp_below_top_is_used_then_refused() {
    let mut s = Substrate::new(ESTATE, HLC::new(i64::MAX, i32::MAX - 1, 1));
    capture(&mut s).unwrap();
    assert_eq!(s.audit_events.last().unwrap().hlc, HLC::new(i64::MAX, i32::MAX, 1));
    assert_eq!(s.hlc, HLC::new(i64::MAX, i32::MAX, 1));
    let before = snapshot(&s);
    assert_eq!(capture(&mut s), Err(SubstrateError::CounterExhausted(HLCError::CounterExhausted)));
    assert_eq!(snapshot(&s), before);
}

#[test]
fn stamp_carries_at_counter_max() {
    let mut s = Substrate::new(ESTATE, HLC::new(5, i32::MAX, 1));
    capture(&mut s).unwrap();
    assert_eq!(s.audit_events.last().unwrap().hlc, HLC::new(6, 0, 1));
    assert_eq!(s.hlc, HLC::new(6, 0, 1));
}
