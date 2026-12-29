import Foundation

/// Immutable lifecycle status for one credential record.
public enum TrustedDeviceCredentialStatus: String, Sendable, Codable, Hashable {
    case active
    case revoked
}
