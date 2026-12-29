import Foundation

/// CONTRACT-06: The daemon's response to an execute-import request.
///
/// PLAN-BEFORE-MUTATION: this outcome is only reachable through the model
/// when it held a plan with executionPermitted == true. A `.denied` or
/// `.failed` execution is stored verbatim — the model never promotes either
/// to a submitted state.
public enum ImportExecutionOutcome: Sendable, Equatable {
    /// The daemon accepted the import job. `jobID` is stable (CONTRACT-08).
    case submitted(jobID: TransferJobID)
    /// The daemon denied execution (permission revoked, policy changed, etc.).
    case denied(reason: String)
    /// Execution failed for a system reason.
    case failed(reason: String)
}
