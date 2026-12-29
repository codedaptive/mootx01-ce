import GeniusLocusKit

func dutyDrainLineDue(lastRemaining: Int?, report: DutyDrainReport) -> Bool {
    dutyLineDue(
        lastRemaining: lastRemaining,
        madeProgress: report.kind == .factExtraction ? report.unitsPaid > 0 : report.madeProgress,
        remaining: report.remainingDebt)
}
