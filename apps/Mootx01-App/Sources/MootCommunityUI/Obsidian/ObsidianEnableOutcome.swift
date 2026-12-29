import Foundation

// MARK: - ObsidianEnableOutcome

/// CONTRACT-05: The daemon's response to an enable-sync request.
///
/// Fail-closed: if the daemon does not return `.enabled`, the model preserves
/// the caller's draft state and surfaces the refusal or failure verbatim.
public enum ObsidianEnableOutcome: Sendable, Equatable {
    /// Synchronization has been enabled; the daemon is now active.
    case enabled
    /// The daemon refused (e.g. authorization missing, policy violation).
    case refused(reason: String)
    /// The operation failed for a system reason.
    case failed(reason: String)
}
