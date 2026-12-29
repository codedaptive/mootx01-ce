import Foundation

// MARK: - ObsidianRetryOutcome

/// CONTRACT-05: The daemon's response to a retry-sync request.
///
/// Retry must only be offered when the current status is retryable
/// (requirement 6). The model must not offer retry controls for non-retryable
/// conditions. The outcome is always the daemon's word — never inferred.
public enum ObsidianRetryOutcome: Sendable, Equatable {
    /// The daemon accepted the retry; sync is restarting.
    case restarted
    /// The daemon refused the retry (e.g. condition is no longer retryable).
    case refused(reason: String)
    /// The retry attempt failed for a system reason.
    case failed(reason: String)
}
