import Foundation

public extension SecretSyncCanonicalEncodable {
    /// Produce the schema-versioned, domain-separated bytes used for signing
    /// or content addressing. This function performs no digest or signature.
    func canonicalBytes() throws -> Data {
        try SecretSyncCanonicalEncoding.encode(
            domain: canonicalDomain,
            fields: canonicalFields()
        )
    }
}
