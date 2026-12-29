import Foundation

/// Opaque reference to signing-key material held by a custody provider.
///
/// The identifier is only a provider-local lookup token. It cannot export or
/// reconstruct signing-key material.
public struct SigningPrivateKeyHandle:
    RawRepresentable,
    Sendable,
    Codable,
    Hashable
{
    public let rawValue: UUID

    public init(rawValue: UUID) {
        self.rawValue = rawValue
    }

    public init(_ rawValue: UUID) {
        self.rawValue = rawValue
    }
}
