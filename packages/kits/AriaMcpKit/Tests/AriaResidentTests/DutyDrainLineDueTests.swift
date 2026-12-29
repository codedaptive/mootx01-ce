import Testing
@testable import AriaResident
@testable import GeniusLocusKit

@Suite("Duty drain line due")
struct DutyDrainLineDueTests {
    @Test(arguments: [
        ("first report", Optional<Int>.none, DutyKind.spanEncode, false, 0, 5, true),
        ("unchanged, no progress", 5, .spanEncode, false, 0, 5, false),
        ("progress", 5, .spanEncode, true, 3, 5, true),
        ("remaining moved", 5, .spanEncode, false, 0, 4, true),
        ("fact: progress flag without units", 5, .factExtraction, true, 0, 5, false),
        ("fact: units paid", 5, .factExtraction, false, 2, 5, true),
    ])
    func dutyDrainLineDueRows(row: (String, Int?, DutyKind, Bool, Int, Int, Bool)) {
        var report = DutyDrainReport(kind: row.2, jobsRun: 1, unitsPaid: row.4, remainingDebt: row.5)
        report.madeProgress = row.3
        #expect(dutyDrainLineDue(lastRemaining: row.1, report: report) == row.6)
    }
}
