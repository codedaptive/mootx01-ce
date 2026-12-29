use genius_locus_kit::brain::duty_queue::{DutyClaim, DutyKind, DutyRetrainOutcome, RetrainBasisReason};
use genius_locus_kit::coordinator::GeniusLocusKitError;
use locus_kit::estate_types::OwnerCredentials;

use crate::retrain_span_parity::{provision, provision_with_store};

const NOW: i64 = 1_750_000_001_000;
const KIND: DutyKind = DutyKind::RetrainBasis;

#[test]
fn a_provider_run_the_estate_closed_under_commits_nothing() {
    for (case, reopened) in [("closed", false), ("closed and reopened", true)] {
        let (mut coord, handle, store) = provision_with_store();
        let corpus = coord.corpus_handle(&handle).unwrap();
        assert!(!corpus.basis_retrain_owed().unwrap(), "{case}: only provider training is owed");
        assert!(coord.enqueue_retrain_basis(&handle, RetrainBasisReason::CensusDebt, NOW).unwrap(), "{case}");
        let DutyClaim::Work(work) = coord.claim_duty(&handle, KIND, NOW).unwrap() else { panic!("{case}: nothing claimed") };
        coord.close(&handle).unwrap();
        if reopened {
            assert_eq!(coord.open(store, OwnerCredentials::new("retrain-span"), 1, 10).unwrap(), handle, "{case}");
        }
        let generation = coord.recall_generation(&handle);
        let held = coord.resident_registries(&handle).contains(&"recall_generations");
        let output = work.run(&coord.foreground_gate());
        assert!(corpus.provider_train_owed().unwrap(), "{case}: the provider job stays queued");
        assert_eq!(coord.commit_duty(&handle, output, NOW),
            Err(GeniusLocusKitError::EstateNotOpen { estate_uuid: handle.estate_uuid }), "{case}");
        assert_eq!(coord.recall_generation(&handle), generation, "{case}");
        assert_eq!(coord.resident_registries(&handle).contains(&"recall_generations"), held, "{case}");
    }
}

#[test]
fn a_yielded_retrain_keeps_its_reason() {
    let (mut coord, handle) = provision();
    let corpus = coord.corpus_handle(&handle).unwrap();
    while corpus.run_provider_train_duty(NOW).unwrap() {}
    assert!(coord.enqueue_retrain_basis(&handle, RetrainBasisReason::VocabularyDrift, NOW).unwrap());
    let DutyClaim::Work(work) = coord.claim_duty(&handle, KIND, NOW).unwrap() else { panic!("nothing claimed") };
    let ticket = coord.foreground_gate().enter();
    let output = work.run(&coord.foreground_gate());
    assert_eq!(coord.commit_duty(&handle, output, NOW).unwrap().jobs_run, 0);
    drop(ticket);
    let report = coord.drain_duty(&handle, KIND, NOW + 60_000).unwrap();
    assert_eq!((report.jobs_run, report.retrain_outcome), (1, DutyRetrainOutcome::Completed));
}
