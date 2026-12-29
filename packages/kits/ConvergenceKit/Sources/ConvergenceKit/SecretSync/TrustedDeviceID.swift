import Foundation

/// Stable device identity used by the SecretSync trust plane.
///
/// This UUID is intentionally unrelated to ConvergenceKit's reusable HLC
/// `DeviceSlot`; an HLC slot is never an authorization identity.
public struct TrustedDeviceID: RawRepresentable, Sendable, Codable, Hashable {
    public let rawValue: UUID

    public init(rawValue: UUID) {
        self.rawValue = rawValue
    }

    public init(_ rawValue: UUID) {
        self.rawValue = rawValue
    }
}
