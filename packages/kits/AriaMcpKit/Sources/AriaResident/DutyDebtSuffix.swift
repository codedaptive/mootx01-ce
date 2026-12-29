import GeniusLocusKit

func dutyDebtSuffix(_ status: DutyDebtStatus) -> String {
    if status.payable >= status.owed { return "" }
    if let reason = status.stopReason { return ", lane off: \(reason)" }
    return ", \(status.payable) payable"
}
