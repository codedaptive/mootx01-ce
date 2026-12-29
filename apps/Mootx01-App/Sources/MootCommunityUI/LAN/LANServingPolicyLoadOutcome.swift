import Foundation

/// Result of reading the current serving policy from the daemon.
///
/// A policy read can fail independently of the serving-status read. Keeping
/// that failure typed prevents an unavailable daemon from being represented as
/// a valid policy with zero eligible and zero excluded records.
public enum LANServingPolicyLoadOutcome: Sendable, Equatable {
    case loaded(LANServingPolicy)
    case blocked(reason: String)
    case failed(reason: String)
}
