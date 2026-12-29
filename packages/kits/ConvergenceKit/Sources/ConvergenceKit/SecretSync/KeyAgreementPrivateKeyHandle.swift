import Foundation

/// Opaque reference to key-agreement material held by a custody provider.
///
/// A distinct type prevents a signing handle from being passed to an agreement
/// operation even when a provider happens to use the same identifier format.
public struct KeyAgreementPrivateKeyHandle:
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
