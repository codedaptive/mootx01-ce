import Foundation

/// A strictly parsed canonical document.
public struct SecretSyncCanonicalDocument: Sendable, Equatable {
    public let schemaVersion: UInt16
    public let domain: SecretSyncCanonicalDomain
    public let fields: [SecretSyncCanonicalField]
}
