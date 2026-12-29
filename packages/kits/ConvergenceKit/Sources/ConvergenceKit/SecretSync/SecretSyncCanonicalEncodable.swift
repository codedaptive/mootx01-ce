import Foundation

/// A model that supplies explicitly tagged values for canonical encoding.
public protocol SecretSyncCanonicalEncodable: Sendable {
    var canonicalDomain: SecretSyncCanonicalDomain { get }
    func canonicalFields() throws -> [SecretSyncCanonicalField]
}
