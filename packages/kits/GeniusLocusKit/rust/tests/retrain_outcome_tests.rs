// codechi:test rit
use genius_locus_kit::brain::duty_queue::{DutyKind, DutyRetrainOutcome, RetrainBasisReason};
use genius_locus_kit::coordinator::{DrainStatus, EstateCoordinator};
use genius_locus_kit::handle::EstateHandle;

use crate::attached_corpus::{attached_corpus, register_attached};
use crate::retrain_span_parity::provision;

const NOW: i64 = 1_750_000_001_000;

fn attach_trainable(coord: &mut EstateCoordinator, handle: &EstateHandle) {
    let corpus = attached_corpus(coord, handle, corpus_kit_providers::default_ensemble());
    register_attached(coord, handle, corpus);
}

#[test]
fn drain_duty_reports_the_retrain_outcome() {
    type Prepare = fn(&mut EstateCoordinator, &EstateHandle);
    let rows: [(&str, DutyKind, Prepare, DutyRetrainOutcome); 4] = [
        ("completed", DutyKind::RetrainBasis, attach_trainable, DutyRetrainOutcome::Completed),
        ("degraded", DutyKind::RetrainBasis, |coord, handle| {
            attach_trainable(coord, handle);
            coord.set_retraining_budget_override(Some(corpus_kit::RetrainingBudget::new(1, usize::MAX, None)));
        }, DutyRetrainOutcome::Degraded),
        ("provider only", DutyKind::RetrainBasis, |coord, handle| {
            let corpus = coord.corpus_handle(handle).unwrap();
            assert!(!corpus.basis_retrain_owed().unwrap());
            assert!(corpus.provider_train_owed().unwrap());
        }, DutyRetrainOutcome::NoRetrainRan),
        ("not a retrain", DutyKind::FactsBackfill, |_, _| {}, DutyRetrainOutcome::NoRetrainRan),
    ];
    for (case, kind, prepare, expected) in rows {
        let (mut coord, handle) = provision();
        prepare(&mut coord, &handle);
        let queued = if kind == DutyKind::RetrainBasis {
            coord.enqueue_retrain_basis(&handle, RetrainBasisReason::CensusDebt, NOW)
        } else {
            coord.enqueue_duty(&handle, kind, NOW)
        };
        assert!(queued.unwrap(), "{case}");
        let report = coord.drain_duty(&handle, kind, NOW).unwrap();
        assert_eq!((report.jobs_run, report.retrain_outcome), (1, expected), "{case}");
    }
}

#[test]
fn retrain_basis_lane_counts_provider_train_owed() {
    for (case, provider_owed, pending) in [("provider only", true, 1), ("neither", false, 0)] {
        let (coord, handle) = provision();
        let corpus = coord.corpus_handle(&handle).unwrap();
        if !provider_owed {
            assert!(corpus.run_provider_train_duty(NOW).unwrap(), "{case}");
        }
        assert!(!corpus.basis_retrain_owed().unwrap(), "{case}");
        assert_eq!(corpus.provider_train_owed().unwrap(), provider_owed, "{case}");
        let statuses = coord.drain_statuses_at(&handle, NOW).unwrap();
        let lane = statuses.iter().find(|lane| lane.name == DrainStatus::RETRAIN_BASIS_NAME).unwrap();
        assert_eq!(lane.pending, pending, "{case}");
    }
}
