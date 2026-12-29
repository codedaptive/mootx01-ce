// codechi:test zit
//! Basis slots compared with their LocusKit adjective enums.

use std::collections::HashSet;
use locus_kit::adjectives::{AdjectiveExportability, AdjectiveSensitivity, State, Trust};
use super::{basis_legal_values, sorted, state_raws};

#[test]
fn pair_1_state_basis_equals_state_raws() {
    let basis = basis_legal_values("state")
        .expect("basis slot 'state' not found or has empty legal_values");
    let canonical = state_raws();
    assert_eq!(basis, canonical, "state-basis drift: basis {:?} != State {:?}", sorted(&basis), sorted(&canonical));
}

#[test]
fn pair_1_state_basis_raw_spot_checks() {
    for (name, actual, expected) in [
        ("active", State::Active as i64, 0),
        ("pending", State::Pending as i64, 1),
        ("superseded", State::Superseded as i64, 16),
        ("rejected", State::Rejected as i64, 32),
        ("tombstoned", State::Tombstoned as i64, 33),
    ] {
        assert_eq!(actual, expected, "State::{name} raw");
    }
}

#[test]
fn pair_2_sensitivity_basis_equals_adjective_sensitivity_raws() {
    let basis = basis_legal_values("sensitivity")
        .expect("basis slot 'sensitivity' not found or has empty legal_values");
    let canonical: HashSet<_> = [
        AdjectiveSensitivity::Normal as i64,
        AdjectiveSensitivity::Elevated as i64,
        AdjectiveSensitivity::Restricted as i64,
        AdjectiveSensitivity::Secret as i64,
    ].into_iter().collect();
    assert_eq!(basis, canonical, "sensitivity-basis drift: basis {:?} != AdjectiveSensitivity {:?}", sorted(&basis), sorted(&canonical));
}

#[test]
fn pair_3_exportability_basis_equals_adjective_exportability_raws() {
    let basis = basis_legal_values("exportability")
        .expect("basis slot 'exportability' not found or has empty legal_values");
    let canonical: HashSet<_> = [
        AdjectiveExportability::Private as i64,
        AdjectiveExportability::Public as i64,
    ].into_iter().collect();
    assert_eq!(basis, canonical, "exportability-basis drift: basis {:?} != AdjectiveExportability {:?}", sorted(&basis), sorted(&canonical));
}

#[test]
fn pair_4_trust_basis_equals_trust_raws() {
    let basis = basis_legal_values("trust")
        .expect("basis slot 'trust' not found or has empty legal_values");
    let canonical: HashSet<_> = [
        Trust::Verbatim as i64,
        Trust::Observed as i64,
        Trust::Imported as i64,
        Trust::Canonical as i64,
        Trust::Derived as i64,
        Trust::Proposed as i64,
        Trust::Ambient as i64,
    ].into_iter().collect();
    assert_eq!(basis, canonical, "trust-basis drift: basis {:?} != Trust {:?}", sorted(&basis), sorted(&canonical));
}

#[test]
fn pair_4_trust_basis_raw_spot_checks() {
    for (name, actual, expected) in [
        ("verbatim", Trust::Verbatim as i64, 0),
        ("canonical", Trust::Canonical as i64, 3),
        ("ambient", Trust::Ambient as i64, 6),
    ] {
        assert_eq!(actual, expected, "Trust::{name} raw");
    }
}
