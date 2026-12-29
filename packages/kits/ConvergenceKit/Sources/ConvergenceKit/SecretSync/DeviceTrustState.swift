import Foundation

/// Immutable trust decision carried by a monotonic policy epoch.
public enum DeviceTrustState: String, Sendable, Codable, Hashable {
    case pendingEnrollment
    case trusted
    case revoked
}
