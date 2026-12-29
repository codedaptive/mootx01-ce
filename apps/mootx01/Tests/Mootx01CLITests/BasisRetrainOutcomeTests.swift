@testable import GeniusLocusKit
import Testing
@testable import mootx01

@Suite("Basis retrain outcome")
struct BasisRetrainOutcomeTests {
    static let cases: [(DutyRetrainOutcome, String?)] = [
        (.completed, "mootx01 drain: basis retrain complete"),
        (.degraded, "mootx01 drain: basis retrain degraded — a backstop was reached; the serving basis is kept and the retrain is still owed"),
        (.noRetrainRan, nil),
    ]

    @Test(arguments: cases)
    func reportLine(outcome: DutyRetrainOutcome, expected: String?) {
        var report = DutyDrainReport(kind: .retrainBasis, jobsRun: 1, unitsPaid: 0, remainingDebt: 1)
        report.retrainOutcome = outcome
        #expect(BasisRetrainOutcome.line(report) == expected)
    }
}
