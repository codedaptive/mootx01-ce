import Foundation

// MARK: - LANAuthenticationState

/// CONTRACT-07: Daemon-reported authentication state for active LAN serving.
///
/// The daemon owns authentication tokens; this enum is a typed projection of
/// what the daemon reports. The model never generates, validates, or renews
/// tokens itself — it renders this state verbatim.
///
/// Requirement 8: expired auth must be reported, not hidden or treated as
/// valid. A `.valid` auth state can only appear if the daemon confirms it.
public enum LANAuthenticationState: Sendable, Equatable {
    /// A valid auth token is in use (daemon-confirmed).
    case valid
    /// The authentication token has expired; re-authorization is required.
    case expired
    /// No authentication has been obtained yet (pre-start or post-stop state).
    case notObtained
}
