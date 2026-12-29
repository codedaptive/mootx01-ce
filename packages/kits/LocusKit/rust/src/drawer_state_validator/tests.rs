// codechi:test zit
use super::validate;
use crate::adjectives::State;
use crate::error::LocusKitError;
use substrate_lib::row_state::RowVerb::*;

// Tests cover the legal-transition surface as exercised through
// SubstrateLib's transition map. LocusKit does not re-test cookbook §9.2,
// which is SubstrateLib's job; these tests cover the LocusKit adapter
// (verb mapping, state conversion, error conversion) end to end.

// --- Legal transitions (verb determines target) ---

#[test]
fn pending_to_active_via_observe() {
    assert!(validate(State::Pending, State::Active, Observe).is_ok());
}

#[test]
fn pending_to_rejected_via_reject() {
    assert!(validate(State::Pending, State::Rejected, Reject).is_ok());
}

#[test]
fn pending_to_withdrawn_via_retract() {
    // Direct retraction from pending is legal (cookbook §9.2).
    assert!(validate(State::Pending, State::Withdrawn, Retract).is_ok());
}

#[test]
fn active_to_contested_via_contest() {
    assert!(validate(State::Active, State::Contested, Contest).is_ok());
}

#[test]
fn contested_to_active_via_resolve_contest() {
    assert!(validate(State::Contested, State::Active, ResolveContest).is_ok());
}

#[test]
fn active_to_decayed_via_decay() {
    assert!(validate(State::Active, State::Decayed, Decay).is_ok());
}

#[test]
fn active_to_withdrawn_via_retract() {
    assert!(validate(State::Active, State::Withdrawn, Retract).is_ok());
}

#[test]
fn active_to_expired_via_expire() {
    assert!(validate(State::Active, State::Expired, Expire).is_ok());
}

#[test]
fn decayed_to_active_via_observe() {
    // Re-observation revives a decayed row per cookbook §9.2.
    assert!(validate(State::Decayed, State::Active, Observe).is_ok());
}

#[test]
fn active_to_accepted_via_promote() {
    assert!(validate(State::Active, State::Accepted, Promote).is_ok());
}

#[test]
fn active_to_tombstoned_via_tombstone() {
    assert!(validate(State::Active, State::Tombstoned, Tombstone).is_ok());
}

#[test]
fn legal_contested_to_superseded_via_supersede() {
    // LOCUSKIT_SPEC § 9 (supersede): SubstrateLib's lifecycle table (2.4.0) admits
    // contested → superseded via Supersede. The validator defers to the
    // automaton, so the edge is legal here too.
    assert!(validate(State::Contested, State::Superseded, Supersede).is_ok());
}

#[test]
fn illegal_pending_to_superseded_via_supersede() {
    // LOCUSKIT_SPEC § 9 (supersede) admits contested, not pending: pending → superseded via
    // Supersede stays refused.
    assert!(validate(State::Pending, State::Superseded, Supersede).is_err());
}

#[test]
fn legal_withdrawn_to_active_revive() {
    // revive (cookbook §9.3): withdrawn → active via Observe — unwithdraw.
    assert!(validate(State::Withdrawn, State::Active, Observe).is_ok());
}

#[test]
fn legal_expired_to_active_revive() {
    // revive (cookbook §9.3): expired → active via Observe — TTL revive.
    assert!(validate(State::Expired, State::Active, Observe).is_ok());
}

#[test]
fn legal_superseded_to_active_revive() {
    // revive (cookbook §9.3): the automaton admits superseded → active; the
    // lineage-conflict rule is enforced at Estate::mutate_at's revive guard,
    // not in this stateless transition check.
    assert!(validate(State::Superseded, State::Active, Observe).is_ok());
}

#[test]
fn illegal_tombstoned_to_accepted() {
    // Tombstoned is a terminal state.
    assert!(validate(State::Tombstoned, State::Accepted, Promote).is_err());
}

#[test]
fn illegal_accepted_to_tombstoned_s3() {
    // S-3 (cookbook §9.5): Accepted MUST NOT transition to Tombstoned.
    // SubstrateLib's transition map omits the entry, which enforces it.
    assert!(validate(State::Accepted, State::Tombstoned, Tombstone).is_err());
}

#[test]
fn illegal_rejected_to_active() {
    assert!(validate(State::Rejected, State::Active, Observe).is_err());
}

#[test]
fn illegal_accepted_to_active() {
    assert!(validate(State::Accepted, State::Active, Observe).is_err());
}

// ---- contested → rejected ----

#[test]
fn contested_to_rejected_via_reject() {
    // Cookbook §9.2: a contested memory judged false is terminally
    // rejectable. Both Pending and Contested may transition via Reject.
    assert!(validate(State::Contested, State::Rejected, Reject).is_ok());
}

#[test]
fn accepted_to_rejected_illegal() {
    // Accepted has passed review, so a reject verdict on it must fail;
    // only Pending and Contested are legal sources of Reject.
    assert!(validate(State::Accepted, State::Rejected, Reject).is_err());
}

#[test]
fn active_to_rejected_illegal() {
    // Active → Reject is not in the §9.2 transition table.
    // Only Pending and Contested may be rejected.
    assert!(validate(State::Active, State::Rejected, Reject).is_err());
}

// --- Error message carries the relevant context ---

#[test]
fn error_carries_raw_values_and_cookbook_reference() {
    let err = validate(State::Active, State::Pending, Observe).unwrap_err();
    match err {
        LocusKitError::DisciplineViolation { from, to, reason } => {
            assert_eq!(from, State::Active.raw_value());
            assert_eq!(to, State::Pending.raw_value());
            assert!(
                reason.contains("§9.2"),
                "reason should reference cookbook §9.2: got {:?}",
                reason
            );
        }
        other => panic!("expected DisciplineViolation, got {:?}", other),
    }
}
