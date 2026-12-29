// codechi:test rit
//! The accepted row of the gate-rejection message table: the
//! gate admits Accepted --Contest--> (cookbook §9.3), so only a reject from
//! accepted carries the audit-grade message. It offers no
//! contest and names the owner path.
use super::describe_gate_rejection::describe_gate_rejection;
use super::describe_verb_error::describe_verb_error;
use super::ever_accepted_messages::EVER_ACCEPTED_ERASE_MESSAGE;
use genius_locus_kit::VerbError;

/// The typed S-3 refusal reads as the erase message on the v1 describe
/// path too, never as LocusKit's reason.
#[test]
fn the_typed_ever_accepted_refusal_describes_as_the_erase_message() {
    assert_eq!(describe_verb_error(&VerbError::EverAcceptedRefused { verb: "expunge".into() }),
        EVER_ACCEPTED_ERASE_MESSAGE);
}

/// The typed discipline violation reads as
/// `<verb> failed: discipline violation (<from>\u{2192}<to>): <reason>`.
#[test]
fn the_typed_discipline_violation_describes_with_its_states_and_reason() {
    assert_eq!(
        describe_verb_error(&VerbError::DisciplineViolation {
            verb: "update".into(), from: 3, to: 5, reason: "illegal state transition".into(),
        }),
        "update failed: discipline violation (3\u{2192}5): illegal state transition"
    );
}

#[test]
fn typed_storage_failure_describes_with_verb_and_reason() {
    assert_eq!(
        describe_verb_error(&VerbError::UnderlyingStorageFailure {
            verb: "captureBatch".into(),
            class: persistence_kit::StorageErrorClass::TransactionConflict,
            reason: "transaction conflict: transaction still open".into(),
        }),
        "captureBatch failed: transaction conflict: transaction still open"
    );
}

#[test]
fn accepted_reject_message_names_the_owner_path_not_contest() {
    let reject = describe_gate_rejection("update", "illegal state transition: accepted --reject-->")
        .expect("a gate refusal parses");
    assert_eq!(
        reject,
        "update failed: accepted memories are audit-grade and cannot be rejected or erased by an agent; supersede or withdraw it instead; only the estate owner can remove it; ask the owner rather than act for them"
    );
    assert!(!reject.contains("contest"));
    assert_eq!(
        describe_gate_rejection("update", "illegal state transition: accepted --tombstone-->").as_deref(),
        Some("update failed: the memory's current state (accepted) does not allow this mutation; check it with moot_memory_search")
    );
    let contest = describe_gate_rejection("update", "illegal state transition: accepted --contest-->")
        .expect("a gate refusal parses");
    assert!(!contest.contains("cannot be rejected"), "Accepted --Contest--> is legal; it never takes the reject message");
}

/// The ever-accepted erase refusal text, pinned byte for byte.
#[test]
fn ever_accepted_erase_message_is_the_k1_b_text() {
    assert_eq!(
        EVER_ACCEPTED_ERASE_MESSAGE,
        "erase failed: this memory was accepted, and accepted memories are audit-grade: no agent confirmation can erase one, even after it is contested, superseded or withdrawn; only the estate owner can remove it; ask the owner rather than act for them"
    );
}
