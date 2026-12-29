import Foundation

/// Lifecycle state of an immutable transition record set.
public enum SecretTransitionState: String, Sendable, Codable, Hashable {
    case staged
    case committed
    case rejected
}
