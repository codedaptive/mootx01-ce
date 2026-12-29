extension DutyDrainReport {
    func settleTotal(adding pass: DutyDrainReport) -> DutyDrainReport {
        var total = DutyDrainReport(kind: kind, jobsRun: jobsRun + pass.jobsRun,
                                    unitsPaid: unitsPaid + pass.unitsPaid, remainingDebt: pass.remainingDebt)
        total.madeProgress = madeProgress || pass.madeProgress
        total.refused = refused + pass.refused
        total.skippedInadmissible = skippedInadmissible + pass.skippedInadmissible
        total.leaseHeld = pass.leaseHeld
        total.retrainOutcome = pass.retrainOutcome == .noRetrainRan ? retrainOutcome : pass.retrainOutcome
        return total
    }
}
