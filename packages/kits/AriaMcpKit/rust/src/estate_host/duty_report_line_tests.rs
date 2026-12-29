// codechi:test rit
// Pins the mapping from a DutyDrainReport's fields to the duty log line.
use genius_locus_kit::brain::duty_queue::{DutyDrainReport, DutyRetrainOutcome};
use genius_locus_kit::brain::duty_queue::DutyKind::SubjectBackfill;

use super::duty_report_line::duty_report_line;

#[test]
fn duty_report_line_maps_fields() {
    let report = DutyDrainReport {
        kind: SubjectBackfill,
        jobs_run: 1,
        units_paid: 3,
        refused: 2,
        skipped_inadmissible: 1,
        remaining_debt: 40,
        made_progress: true,
        lease_held: false,
        retrain_outcome: DutyRetrainOutcome::NoRetrainRan,
    };

    assert_eq!(
        duty_report_line(&report),
        "AriaResident duty subject-backfill: 3 paid, 2 refused, 1 skipped, 40 remaining"
    );
}
