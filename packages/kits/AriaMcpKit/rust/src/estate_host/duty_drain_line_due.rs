use genius_locus_kit::brain::duty_queue::{DutyDrainReport, DutyKind};

pub(crate) fn duty_drain_line_due(last_remaining: Option<usize>, report: &DutyDrainReport) -> bool {
    let progress = if report.kind == DutyKind::FactExtraction {
        report.units_paid > 0
    } else {
        report.made_progress
    };
    super::duty_line_due::duty_line_due(last_remaining, progress, report.remaining_debt)
}
