// codechi:test zit
//! Unit tests for the contradiction proposal operation-failed refusal.

use crate::v2::contradictions::V2ContradictionProposalRefusal;

#[test]
fn operation_failed_uses_operation_failed_code() {
    let refusal = V2ContradictionProposalRefusal::operation_failed("fault".to_owned());
    assert_eq!(refusal.code, "operation_failed");
}

#[test]
fn operation_failed_is_not_retryable() {
    let refusal = V2ContradictionProposalRefusal::operation_failed("fault".to_owned());
    assert!(!refusal.retryable);
}

#[test]
fn operation_failed_recommends_hunting_contradictions() {
    let refusal = V2ContradictionProposalRefusal::operation_failed("fault".to_owned());
    assert_eq!(refusal.recovery, "moot_hunt_contradictions");
}

#[test]
fn operation_failed_preserves_punctuation_and_non_ascii_message() {
    let refusal = V2ContradictionProposalRefusal::operation_failed("Échec: café — déjà vu!".to_owned());
    assert_eq!(refusal.message, "Échec: café — déjà vu!");
}

#[test]
fn operation_failed_preserves_empty_message() {
    let refusal = V2ContradictionProposalRefusal::operation_failed("".to_owned());
    assert_eq!(refusal.message, "");
}
