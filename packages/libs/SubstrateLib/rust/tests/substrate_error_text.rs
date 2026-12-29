// codechi:test rit
//! Pins the `Display` text of `SubstrateError` (`substrate_lib::verbs`, rust/src/verbs/substrate_error.rs).
//!
//! These strings are developer-facing error descriptions, not UI text. They are ASCII
//! and not localized. A `RowState` renders as its derived `Debug` (PascalCase, e.g.
//! `Active`). A `RowId` renders as its derived `Debug`, `RowId(<decimal u128>)`.
//!
//! The Swift twins in Tests/SubstrateLibTests/SubstrateErrorTextTests.swift assert the
//! same literals, including the two wrapped HLC error cases. The Swift file also covers `proposal_required` and
//! `non_proposal_cannot_use_proposal_verb`. This file has no Rust twins for those two
//! cases, because the Rust `SubstrateError` has no variant for them.

use substrate_lib::verbs::{RowId, RowState, SubstrateError};
use substrate_types::hlc::HLCError;

#[test]
fn counter_exhausted_text() {
    assert_eq!(
        SubstrateError::CounterExhausted(HLCError::CounterExhausted).to_string(),
        "audit stamp refused: HLC counter exhausted: no representable successor stamp"
    );
}

#[test]
fn counter_exhausted_wire_length_text() {
    assert_eq!(
        SubstrateError::CounterExhausted(HLCError::InvalidWireLength(3)).to_string(),
        "audit stamp refused: HLC wire length must be 16, got 3"
    );
}

/// An invalid transition names the source state, the verb, and the target state.
#[test]
fn invalid_state_transition_text() {
    let e = SubstrateError::InvalidStateTransition {
        from: RowState::Active,
        to: RowState::Tombstoned,
        verb: "mutate".to_string(),
    };
    assert_eq!(e.to_string(), "invalid transition Active --mutate--> Tombstoned");
}

/// Every `RowState` variant renders under its own PascalCase name, on both sides of
/// the transition.
#[test]
fn invalid_state_transition_state_names() {
    let cases: [(RowState, &str); 10] = [
        (RowState::Active, "invalid transition Active --v--> Active"),
        (RowState::Pending, "invalid transition Pending --v--> Pending"),
        (RowState::Contested, "invalid transition Contested --v--> Contested"),
        (RowState::Accepted, "invalid transition Accepted --v--> Accepted"),
        (RowState::Superseded, "invalid transition Superseded --v--> Superseded"),
        (RowState::Decayed, "invalid transition Decayed --v--> Decayed"),
        (RowState::Withdrawn, "invalid transition Withdrawn --v--> Withdrawn"),
        (RowState::Expired, "invalid transition Expired --v--> Expired"),
        (RowState::Rejected, "invalid transition Rejected --v--> Rejected"),
        (RowState::Tombstoned, "invalid transition Tombstoned --v--> Tombstoned"),
    ];
    for (state, expected) in cases {
        let e = SubstrateError::InvalidStateTransition {
            from: state,
            to: state,
            verb: "v".to_string(),
        };
        assert_eq!(e.to_string(), expected, "state {state:?}");
    }
}

/// The missing-anchor error cites invariant I-16.
#[test]
fn missing_lattice_anchor_text() {
    assert_eq!(
        SubstrateError::MissingLatticeAnchor.to_string(),
        "missing lattice anchor (I-16)"
    );
}

/// The invalid-noun-type error carries no detail.
#[test]
fn invalid_noun_type_text() {
    assert_eq!(SubstrateError::InvalidNounType.to_string(), "invalid noun type");
}

/// A row id renders as the derived `Debug` of `RowId`, its decimal `u128` value inside
/// `RowId(...)`. The id is the estate high half (0x0123456789abcdef) with sequence 1.
#[test]
fn row_not_found_text() {
    let e = SubstrateError::RowNotFound(RowId(0x0123456789abcdef_0000000000000001));
    assert_eq!(
        e.to_string(),
        "row not found: RowId(1512366075204170928967596825190072321)"
    );
}

/// The decimal form has no width limit: zero and `u128::MAX` both render in full.
#[test]
fn row_id_bounds_text() {
    assert_eq!(
        SubstrateError::RowNotFound(RowId(0)).to_string(),
        "row not found: RowId(0)"
    );
    assert_eq!(
        SubstrateError::RowNotFound(RowId(u128::MAX)).to_string(),
        "row not found: RowId(340282366920938463463374607431768211455)"
    );
}

/// The forbidden-combination error prefixes the rule text, which carries its own rule id.
#[test]
fn forbidden_state_combination_text() {
    let e = SubstrateError::ForbiddenStateCombination(
        "S-4: accepted row must have sensitivity <= elevated".into(),
    );
    assert_eq!(
        e.to_string(),
        "forbidden combination: S-4: accepted row must have sensitivity <= elevated"
    );
}

/// Tombstoning an already-tombstoned row names the same id as `RowNotFound` does.
#[test]
fn already_tombstoned_text() {
    let e = SubstrateError::AlreadyTombstoned(RowId(0x0123456789abcdef_0000000000000001));
    assert_eq!(
        e.to_string(),
        "row already tombstoned: RowId(1512366075204170928967596825190072321)"
    );
}
