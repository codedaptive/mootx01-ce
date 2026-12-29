use super::support::{open_one, NOW};
use crate::brain::duty_queue::{DutyKind, DutyRetrainOutcome, RetrainBasisReason};

#[test]
fn a_retrain_claim_takes_the_pending_reason() {
    for (case, slot_emptied, expected) in [
        ("held drift retrains", false, (1, 1, DutyRetrainOutcome::Completed)),
        ("empty slot runs as census debt", true, (1, 0, DutyRetrainOutcome::NoRetrainRan)),
    ] {
        let (mut coord, handle) = open_one();
        assert!(coord.enqueue_retrain_basis(&handle, RetrainBasisReason::VocabularyDrift, NOW).unwrap(), "{case}");
        if slot_emptied {
            coord.pending_retrain_reasons.borrow_mut().remove(&handle);
        }
        let report = coord.drain_duty(&handle, DutyKind::RetrainBasis, NOW).unwrap();
        assert_eq!((report.jobs_run, report.units_paid, report.retrain_outcome), expected, "{case}");
        assert!(!coord.pending_retrain_reasons.borrow().contains_key(&handle), "{case}");
    }
}

#[test]
fn claim_duty_jobs_clears_the_pending_reason() {
    let (coord, handle) = open_one();
    assert!(coord.enqueue_retrain_basis(&handle, RetrainBasisReason::VocabularyDrift, NOW).unwrap());
    assert_eq!(coord.claim_duty_jobs(&handle, DutyKind::RetrainBasis, NOW).unwrap().len(), 1);
    assert!(!coord.pending_retrain_reasons.borrow().contains_key(&handle));
}
