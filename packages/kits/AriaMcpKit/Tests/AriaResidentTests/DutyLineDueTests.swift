import Testing
@testable import AriaResident

@Suite("Duty line due")
struct DutyLineDueTests {
    @Test
    func dutyLineDueSequence() {
        let reports: [(madeProgress: Bool, remaining: Int)] = [
            (false, 188), (false, 188), (false, 188), (false, 187), (false, 187),
            (true, 187), (false, 187), (true, 0), (false, 0),
        ]
        var last: Int? = nil
        var printed: [Bool] = []
        for report in reports {
            printed.append(dutyLineDue(lastRemaining: last, madeProgress: report.madeProgress, remaining: report.remaining))
            last = report.remaining
        }
        #expect(printed == [true, false, false, true, false, true, false, true, false])
    }
}
