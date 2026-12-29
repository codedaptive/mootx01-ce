// DutyReportLine.swift

import GeniusLocusKit

/// The duty log line for one drain: maps a `DutyDrainReport`'s counts onto
/// `dutyLogLine`'s arguments. The Rust twin is `duty_report_line` in
/// rust/src/estate_host/duty_report_line.rs.
func dutyReportLine(_ report: DutyDrainReport) -> String {
    dutyLogLine(
        kind: report.kind, paid: report.unitsPaid, refused: report.refused,
        skipped: report.skippedInadmissible, remaining: report.remainingDebt)
}
