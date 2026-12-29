//! The AriaResident duty stderr line for one drain's report.
//!
//! The Swift twin is `dutyReportLine` in `Sources/AriaResident/DutyReportLine.swift`;
//! the two ports must map the report's fields to the same line.

use genius_locus_kit::brain::duty_queue::DutyDrainReport;

use super::duty_log_line::duty_log_line;

/// Formats the duty line for `r`: its paid units, refusals, inadmissible
/// skips and remaining debt.
pub(crate) fn duty_report_line(r: &DutyDrainReport) -> String {
    duty_log_line(r.kind, r.units_paid, r.refused, r.skipped_inadmissible, r.remaining_debt)
}
