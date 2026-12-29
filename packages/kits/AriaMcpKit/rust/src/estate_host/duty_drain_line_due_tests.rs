use genius_locus_kit::brain::duty_queue::{DutyDrainReport, DutyKind, DutyRetrainOutcome};

use super::duty_drain_line_due::duty_drain_line_due;

#[test]
fn duty_drain_line_due_rows() {
    let rows = [
        ("first report", None, DutyKind::SpanEncode, false, 0, 5, true),
        ("unchanged, no progress", Some(5), DutyKind::SpanEncode, false, 0, 5, false),
        ("progress", Some(5), DutyKind::SpanEncode, true, 3, 5, true),
        ("remaining moved", Some(5), DutyKind::SpanEncode, false, 0, 4, true),
        ("fact: progress flag without units", Some(5), DutyKind::FactExtraction, true, 0, 5, false),
        ("fact: units paid", Some(5), DutyKind::FactExtraction, false, 2, 5, true),
    ];
    let mut failed = Vec::new();
    for (name, last, kind, made_progress, units_paid, remaining_debt, expected) in rows {
        let report = DutyDrainReport {
            kind, jobs_run: 0, units_paid, remaining_debt, made_progress,
            refused: 0, skipped_inadmissible: 0, lease_held: false,
            retrain_outcome: DutyRetrainOutcome::NoRetrainRan,
        };
        if std::panic::catch_unwind(|| {
            assert_eq!(duty_drain_line_due(last, &report), expected, "{name}");
        }).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
