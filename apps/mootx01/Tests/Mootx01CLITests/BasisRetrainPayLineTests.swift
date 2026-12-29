import Foundation
@testable import GeniusLocusKit
import Testing
@testable import mootx01

@Suite("Basis retrain pay line")
struct BasisRetrainPayLineTests {
    static let cases: [(Result<Bool, any Error>, Result<DutyRetrainOutcome, GeniusLocusKitError>, String?, Int)] = [
        (.success(true), .success(.completed), "mootx01 drain: basis retrain complete", 1),
        (.success(false), .success(.degraded),
         "mootx01 drain: basis retrain degraded — a backstop was reached; the serving basis is kept and the retrain is still owed", 1),
        (.success(true), .success(.noRetrainRan), nil, 1),
        (.failure(GeniusLocusKitError.counterExhausted), .success(.completed),
         "mootx01 drain warning: basis retrain error: HLC counter exhausted: the clock cannot mint a later stamp — continuing", 0),
        (.failure(GeniusLocusKitError.estateNotOpen(estateUUID: UUID(uuid: (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 42)))),
         .success(.completed),
         "mootx01 drain: ✗ basis retrain failed: estate 00000000-0000-0000-0000-00000000002A is not open in this kit — run `mootx01 drain` to retry", 0),
        (.success(true), .failure(.counterExhausted),
         "mootx01 drain warning: basis retrain error: HLC counter exhausted: the clock cannot mint a later stamp — continuing", 1),
    ]

    @Test(arguments: cases)
    func payLine(
        queued: Result<Bool, any Error>, payment: Result<DutyRetrainOutcome, GeniusLocusKitError>,
        expected: String?, payCalls: Int
    ) async {
        var pays = 0
        let line = await BasisRetrainPayLine.line(queued: queued) {
            pays += 1
            var report = DutyDrainReport(kind: .retrainBasis, jobsRun: 1, unitsPaid: 0, remainingDebt: 1)
            report.retrainOutcome = try payment.get()
            return report
        }
        #expect(line == expected)
        #expect(pays == payCalls)
    }
}
