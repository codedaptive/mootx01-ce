import Foundation

// MARK: - LANStartOutcome

/// CONTRACT-07: The daemon's response after a start-serving request.
///
/// Requirement 3 (verbatim): "Starting service requires the contract's required
/// authorization and reports the actual endpoint and authentication state
/// returned by the daemon."
///
/// Fail-closed: the model advances `servingStatus` to `.active` ONLY on
/// `.started`. A `.denied` or `.failed` must be surfaced verbatim; the model
/// must not optimistically promote itself to an active state.
///
/// Requirement 8: a `.denied` outcome means the daemon enforced policy.
/// No code path in the model bypasses that enforcement.
public enum LANStartOutcome: Sendable, Equatable {
    /// The daemon confirmed serving has started; endpoint and auth are
    /// daemon-supplied and must be rendered verbatim.
    case started(endpoint: String, authState: LANAuthenticationState)
    /// The daemon denied the start (policy, auth, or eligibility enforcement).
    case denied(reason: String)
    /// The start operation failed for a system reason.
    case failed(reason: String)
}
