import Foundation

// MARK: - ReviewModeStatus

/// CONTRACT-04: Canonical status of one review mode slot, as the daemon
/// reports it on the dashboard.
public enum ReviewModeStatus: Sendable, Equatable {
    /// The mode exists and can be started.
    case available
    /// The daemon's schedule says this mode is due now.
    case due
    /// A session is already in progress; the UUID lets the model reconnect to
    /// the same canonical session rather than creating a duplicate.
    case inProgress(sessionID: UUID)
    /// The session was successfully completed. The receipt is the daemon's
    /// official record of what was covered.
    case completed(receipt: ReviewCompletionReceipt)
    /// The daemon cannot offer this mode right now, with an explanation.
    case blocked(reason: String)
}
