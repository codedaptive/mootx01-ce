import Foundation

extension SecretPolicyValidator {
    static func requireDigest<T: SecretSyncCanonicalEncodable>(
        _ value: T,
        expected: SecretRecordDigest,
        domain: SecretSyncCanonicalDomain,
        digester: any SecretSyncDigesting
    ) throws {
        guard try digester.digest(canonicalBytes: value.canonicalBytes()) == expected else {
            throw SecretPolicyValidationError.digestMismatch(domain: domain)
        }
    }
}
