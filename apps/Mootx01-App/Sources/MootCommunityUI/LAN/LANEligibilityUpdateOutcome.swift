import Foundation

// MARK: - LANEligibilityUpdateOutcome

/// CONTRACT-07: The daemon's response to an eligibility-refresh request.
///
/// Requirement 6 (verbatim): "Changing eligibility updates the displayed
/// effective state after daemon confirmation."
///
/// The model updates counts ONLY on `.updated` from the daemon — never
/// optimistically.
public enum LANEligibilityUpdateOutcome: Sendable, Equatable {
    /// The daemon re-evaluated eligibility and returned new counts.
    case updated(newEligibleCount: Int, newIneligibleCount: Int)
    /// The daemon refused the eligibility change.
    case refused(reason: String)
    /// The update failed for a system reason.
    case failed(reason: String)
}
