// codechi:test zit
use super::*;
use crate::adjectives::State;
use crate::estate_types::LatticeAnchor;

fn sample() -> Proposal {
    Proposal::new(
        "p-1".to_string(),
        "d-1".to_string(),
        LatticeAnchor::udc("547"),
        1_700_000_000,
    )
}

#[test]
fn defaults_match_swift_initializer() {
    let p = sample();
    assert_eq!(p.adjective_bitmap, 0);
    assert_eq!(p.operational_bitmap, 0);
    assert_eq!(p.provenance_bitmap, 0);
    assert_eq!(p.candidate_state, 0);
    assert_eq!(p.justification, None);
    assert_eq!(p.state(), State::Active);
}

#[test]
fn state_decodes_bits_zero_through_five() {
    let mut p = sample();
    p.adjective_bitmap = 1; // Pending
    assert_eq!(p.state(), State::Pending);
    p.adjective_bitmap = 3; // Accepted
    assert_eq!(p.state(), State::Accepted);
    p.adjective_bitmap = 18; // Withdrawn
    assert_eq!(p.state(), State::Withdrawn);
    p.adjective_bitmap = 32; // Rejected
    assert_eq!(p.state(), State::Rejected);
}

#[test]
fn state_ignores_bits_outside_zero_through_five() {
    let mut p = sample();
    // Set bits above the 0..6 window — accessor must ignore them.
    p.adjective_bitmap = (1i64 << 6) | (1i64 << 30);
    assert_eq!(p.state(), State::Active);
}

#[test]
fn lattice_anchor_round_trips() {
    let p = sample();
    assert_eq!(p.lattice_anchor.udc_code, "547");
}

#[test]
fn equality_includes_every_field() {
    let p1 = sample();
    let mut p2 = sample();
    assert_eq!(p1, p2);
    p2.target_row_id = "d-2".to_string();
    assert_ne!(p1, p2);
}
