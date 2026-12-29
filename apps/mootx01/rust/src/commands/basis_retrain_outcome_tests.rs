// codechi:test zut
use genius_locus_kit::brain::duty_queue::{DutyDrainReport, DutyKind, DutyRetrainOutcome};

#[test]
fn basis_retrain_report_line() {
    let rows = [
        (DutyRetrainOutcome::Completed, Some("mootx01 drain: basis retrain complete")),
        (
            DutyRetrainOutcome::Degraded,
            Some("mootx01 drain: basis retrain degraded — a backstop was reached; the serving basis is kept and the retrain is still owed"),
        ),
        (DutyRetrainOutcome::NoRetrainRan, None),
    ];
    for (retrain_outcome, expected) in rows {
        let report = DutyDrainReport {
            kind: DutyKind::RetrainBasis, jobs_run: 1, units_paid: 0, remaining_debt: 1, refused: 0,
            skipped_inadmissible: 0, made_progress: false, lease_held: false, retrain_outcome,
        };
        assert_eq!(super::basis_retrain_outcome_line(&report).as_deref(), expected, "row: {retrain_outcome:?}");
    }
}
