// codechi:test zut
use genius_locus_kit::brain::duty_queue::{DutyDrainReport, DutyKind, DutyRetrainOutcome};
use genius_locus_kit::GeniusLocusKitError;

#[test]
fn basis_retrain_pay_line() {
    let mut closed_uuid = [0u8; 16];
    closed_uuid[15] = 0x2A;
    let rows = [
        ("completed", Ok(true), Ok(DutyRetrainOutcome::Completed), Some("mootx01 drain: basis retrain complete"), 1),
        (
            "already queued, degraded", Ok(false), Ok(DutyRetrainOutcome::Degraded),
            Some("mootx01 drain: basis retrain degraded — a backstop was reached; the serving basis is kept and the retrain is still owed"), 1,
        ),
        ("not run", Ok(true), Ok(DutyRetrainOutcome::NoRetrainRan), None, 1),
        (
            "refused", Err(GeniusLocusKitError::CounterExhausted), Ok(DutyRetrainOutcome::Completed),
            Some("mootx01 drain warning: basis retrain error: HLC counter exhausted: the clock cannot mint a later stamp — continuing"), 0,
        ),
        (
            "closed", Err(GeniusLocusKitError::EstateNotOpen { estate_uuid: closed_uuid }), Ok(DutyRetrainOutcome::Completed),
            Some("mootx01 drain: ✗ basis retrain failed: estate 00000000-0000-0000-0000-00000000002A is not open in this kit — run `mootx01 drain` to retry"), 0,
        ),
        (
            "pay failed", Ok(true), Err(GeniusLocusKitError::CounterExhausted),
            Some("mootx01 drain warning: basis retrain error: HLC counter exhausted: the clock cannot mint a later stamp — continuing"), 1,
        ),
    ];
    for (row, queued, payment, expected, expected_pays) in rows {
        let mut pays = 0;
        let line = super::basis_retrain_pay_line(queued, || {
            pays += 1;
            payment.map(|retrain_outcome| DutyDrainReport {
                kind: DutyKind::RetrainBasis, jobs_run: 1, units_paid: 0, remaining_debt: 1, refused: 0,
                skipped_inadmissible: 0, made_progress: false, lease_held: false, retrain_outcome,
            })
        });
        assert_eq!(line.as_deref(), expected, "row: {row}");
        assert_eq!(pays, expected_pays, "row: {row}: pay calls");
    }
}
