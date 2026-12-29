// Pins the mapping from a DutyDrainReport's fields to the duty log line.

import Testing
@testable import AriaResident
@testable import GeniusLocusKit

@Suite("Duty report line")
struct DutyReportLineTests {
    @Test
    func dutyReportLineMapsFields() {
        var report = DutyDrainReport(kind: .subjectBackfill, jobsRun: 1, unitsPaid: 3, remainingDebt: 40)
        report.refused = 2
        report.skippedInadmissible = 1
        #expect(dutyReportLine(report) == "AriaResident duty subject-backfill: 3 paid, 2 refused, 1 skipped, 40 remaining")
    }
}
