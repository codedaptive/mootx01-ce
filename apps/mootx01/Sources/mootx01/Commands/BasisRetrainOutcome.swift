import GeniusLocusKit

enum BasisRetrainOutcome {
    static let degraded = "basis retrain degraded — a backstop was reached; the serving basis is kept and the retrain is still owed"

    static func line(_ report: DutyDrainReport) -> String? {
        switch report.retrainOutcome {
        case .completed:
            "mootx01 drain: basis retrain complete"
        case .degraded:
            "mootx01 drain: \(degraded)"
        case .noRetrainRan:
            nil
        }
    }
}
