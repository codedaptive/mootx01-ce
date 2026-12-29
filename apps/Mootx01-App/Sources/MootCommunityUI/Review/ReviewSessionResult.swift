import Foundation

// MARK: - ReviewSessionResult

/// The result of loading or reconnecting to a session via the port.
public enum ReviewSessionResult: Sendable, Equatable {
    /// A session — either freshly created or canonically reconnected.
    case session(ReviewSession)
    /// The daemon could not produce a session; the reason explains why.
    case blocked(reason: String)
}
