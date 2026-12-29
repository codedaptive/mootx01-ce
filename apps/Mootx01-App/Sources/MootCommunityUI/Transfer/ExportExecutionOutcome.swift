import Foundation

/// CONTRACT-06: The daemon's response to an execute-export request.
///
/// Requirement 2: data does not leave the estate until after the daemon
/// accepts and begins executing. A `.denied` or `.failed` result guarantees
/// no export file was written.
public enum ExportExecutionOutcome: Sendable, Equatable {
    /// The daemon accepted the export job. `jobID` is stable (CONTRACT-08).
    case submitted(jobID: TransferJobID)
    /// The daemon denied execution.
    case denied(reason: String)
    /// Execution failed for a system reason.
    case failed(reason: String)
}
