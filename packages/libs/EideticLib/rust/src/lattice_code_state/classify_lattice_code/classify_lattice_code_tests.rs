// codechi:test zit
use super::*;
use std::collections::HashSet;

// ── classify_lattice_code ────────────────────────────────────────────

#[test]
fn classify_known_code() {
    let known: HashSet<String> = ["540".to_string()].into();
    let state = classify_lattice_code("540", &known);
    assert_eq!(state, LatticeCodeState::Known("540".to_string()));
    assert!(state.is_well_formed());
}

#[test]
fn classify_pending_code() {
    // Well-formed but not in the bound canon: the valid-but-unknown state.
    let known: HashSet<String> = ["540".to_string(), "541".to_string()].into();
    let state = classify_lattice_code("999.42", &known);
    assert_eq!(state, LatticeCodeState::Pending("999.42".to_string()));
    assert!(state.is_well_formed());
}

#[test]
fn classify_malformed_code() {
    let known: HashSet<String> = HashSet::new();
    let state = classify_lattice_code("bogus", &known);
    assert_eq!(state, LatticeCodeState::Malformed("bogus".to_string()));
    assert!(!state.is_well_formed());
}

#[test]
fn empty_known_set_produces_pending_for_well_formed_code() {
    let state = classify_lattice_code("100", &HashSet::new());
    assert_eq!(state, LatticeCodeState::Pending("100".to_string()));
}
