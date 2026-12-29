// codechi:test rit
use super::*;
use crate::community::review::ReviewExpungeError;
use genius_locus_kit::{ExpungeVerbOutcome, VerbDispatchError, VerbError};

#[test]
fn review_expunge_result_copies_every_outcome_field() {
    let result = review_expunge_result(Ok(ExpungeVerbOutcome {
        tombstoned_count: 3,
        refused_sibling_ids: vec!["sibling-a".into(), "sibling-b".into()],
        skipped_above_unlock: 5,
        skipped_not_exportable: 7,
    }))
    .unwrap();

    assert_eq!(result.tombstoned_count, 3);
    assert_eq!(result.refused_sibling_ids, vec!["sibling-a", "sibling-b"]);
    assert_eq!(result.skipped_above_unlock, 5);
    assert_eq!(result.skipped_not_exportable, 7);
}

#[test]
fn review_expunge_result_maps_typed_ever_accepted_refusal() {
    let result = review_expunge_result(Err(VerbDispatchError::Verb(
        VerbError::EverAcceptedRefused { verb: "x".into() },
    )));

    assert!(matches!(result, Err(ReviewExpungeError::EverAcceptedRefused)));
}

#[test]
fn review_expunge_result_does_not_classify_other_verb_errors_by_text() {
    let result = review_expunge_result(Err(VerbDispatchError::Verb(
        VerbError::DisciplineViolation {
            verb: "expunge".into(),
            from: 1,
            to: 2,
            reason: "ever accepted".into(),
        },
    )));

    match result {
        Err(ReviewExpungeError::Other(message)) => assert_eq!(
            message,
            "verb 'expunge' failed in underlying estate: discipline violation (1\u{2192}2): ever accepted"
        ),
        other => panic!("expected Other with the error text, got {other:?}"),
    }
}

#[test]
fn review_expunge_result_maps_non_verb_dispatch_error_to_other() {
    let result = review_expunge_result(Err(VerbDispatchError::FactNotProvisional {
        fact_id: "fact-9".into(),
    }));

    match result {
        Err(ReviewExpungeError::Other(message)) => assert_eq!(message, "fact fact-9 is not provisional"),
        other => panic!("expected Other with the error text, got {other:?}"),
    }
}
