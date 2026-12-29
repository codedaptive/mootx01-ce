use genius_locus_kit::brain::duty_queue::{DutyKind, DutyRetrainOutcome, RetrainBasisReason};
use genius_locus_kit::coordinator::GeniusLocusKitError;

use crate::attached_corpus::{attached_corpus, register_attached};
use crate::retrain_span_parity::provision;

const NOW: i64 = 1_750_000_001_000;

#[test]
fn retrain_basis_reason_rows() {
    use DutyRetrainOutcome::{Completed, NoRetrainRan};
    use RetrainBasisReason::{CensusDebt, VocabularyDrift};

    let rows: [(&str, bool, &[RetrainBasisReason], DutyRetrainOutcome); 4] = [
        ("census with zero debt", false, &[CensusDebt], NoRetrainRan),
        ("drift with zero debt", false, &[VocabularyDrift], Completed),
        ("census then drift with zero debt", false, &[CensusDebt, VocabularyDrift], Completed),
        ("census with debt", true, &[CensusDebt], Completed),
    ];
    for (case, debt_owed, reasons, expected) in rows {
        let (mut coord, handle) = provision();
        if debt_owed {
            let corpus = attached_corpus(&coord, &handle, corpus_kit_providers::default_ensemble());
            register_attached(&mut coord, &handle, corpus);
        } else {
            let corpus = coord.corpus_handle(&handle).unwrap();
            while corpus.run_provider_train_duty(NOW).unwrap() {}
        }
        let debt = coord.duty_debt_at(&handle, DutyKind::RetrainBasis, NOW).unwrap();
        if debt_owed {
            assert!(debt > 0, "{case}: expected positive debt");
        } else {
            assert_eq!(debt, 0, "{case}");
        }
        assert!(coord.enqueue_retrain_basis(&handle, reasons[0], NOW).unwrap(), "{case}");
        for reason in &reasons[1..] {
            coord.enqueue_retrain_basis(&handle, *reason, NOW).unwrap();
        }
        let report = coord.drain_duty(&handle, DutyKind::RetrainBasis, NOW).unwrap();
        assert_eq!((report.jobs_run, report.retrain_outcome), (1, expected), "{case}");
    }
}

#[test]
fn retrain_basis_enqueue_duty_is_refused() {
    let (mut coord, handle) = provision();
    assert_eq!(
        coord.enqueue_duty(&handle, DutyKind::RetrainBasis, NOW),
        Err(GeniusLocusKitError::RetrainBasisReasonRequired),
    );
    let report = coord.drain_duty(&handle, DutyKind::RetrainBasis, NOW).unwrap();
    assert_eq!(report.jobs_run, 0);
}
