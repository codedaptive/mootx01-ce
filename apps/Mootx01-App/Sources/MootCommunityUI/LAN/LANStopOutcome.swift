import Foundation

// MARK: - LANStopOutcome

/// CONTRACT-07: The daemon's response after a stop-serving request.
///
/// Requirement 7 (verbatim): "Stopping service reports completion only when
/// the daemon confirms it is no longer serving."
///
/// `.stopped` is ONLY surfaced here — and only reflected in `servingStatus` —
/// when the daemon explicitly returns this case. A system failure returns
/// `.failed` and does NOT advance `servingStatus` to `.stopped`.
public enum LANStopOutcome: Sendable, Equatable {
    /// The daemon confirmed it is no longer serving.
    case stopped
    /// The stop operation failed for a system reason.
    case failed(reason: String)
}
