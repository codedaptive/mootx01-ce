import Foundation

// MARK: - LANServingStatus

/// CONTRACT-07: Six typed serving statuses reported by the daemon.
///
/// Requirement 4 (verbatim): "The UI distinguishes stopped, starting, active,
/// interrupted, blocked, and failed."
///
/// The model surfaces each case verbatim; it never collapses daemon states.
///
/// Requirement 1: LAN serving is off by default — `LANControlModel` initializes
/// `servingStatus` to `.stopped`, not to any unknown or active state.
///
/// Requirement 7: `.stopped` is a daemon-confirmed state. An unreachable daemon
/// yields `.blocked`, not `.stopped`.
public enum LANServingStatus: Sendable, Equatable {
    /// No LAN serving is active. This is the daemon-confirmed stopped state AND
    /// the model's initial state (requirement 1). An unreachable daemon must NOT
    /// be rendered as `.stopped` — use `.blocked` for that.
    case stopped
    /// A start request has been submitted; awaiting daemon confirmation.
    case starting
    /// The daemon is actively serving on the reported endpoint.
    /// `authState` reflects what the daemon currently reports for this session;
    /// `.expired` must be surfaced, not hidden (requirement 8).
    case active(endpoint: String, authState: LANAuthenticationState)
    /// Serving was interrupted (e.g. network change). The daemon supplies the
    /// reason.
    case interrupted(reason: String)
    /// The daemon cannot serve (e.g. authorization missing, policy violation).
    case blocked(reason: String)
    /// Serving failed for a system reason.
    case failed(reason: String)
}
