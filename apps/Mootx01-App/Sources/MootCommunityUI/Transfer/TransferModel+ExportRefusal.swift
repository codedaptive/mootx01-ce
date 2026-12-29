import Foundation

extension TransferModel {

    /// The daemon's refusal of an export whose chosen folder already holds an
    /// entry with the chosen name, or nil when none of the plan outcome, the
    /// latest execute outcome or the export job state (failed, no partial work) carries it.
    ///
    /// This is a refusal, not a failure: the daemon's refusal writes and
    /// replaces nothing, and the user goes on by picking another name. It is read from
    /// the latest plan outcome (the adapter carries a plan-time refusal as
    /// `.failed`), the latest execute outcome, and the export job state.
    var exportRefusal: CommunityDaemonReason? {
        let code = "destination-exists"
        var reasons: [String] = []
        if case .failed(let reason) = lastExportPlanOutcome { reasons.append(reason) }
        switch lastExportExecuteOutcome {
        case .failed(let reason), .denied(let reason): reasons.append(reason)
        case .submitted, nil: break
        }
        if case .failed(let reason, nil) = exportJobState { reasons.append(reason) }
        return reasons.contains(code) ? CommunityDaemonReason(code: code) : nil
    }
}
