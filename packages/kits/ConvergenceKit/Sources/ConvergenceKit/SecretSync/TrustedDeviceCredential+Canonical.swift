import Foundation

extension TrustedDeviceCredential {
    public var canonicalDomain: SecretSyncCanonicalDomain {
        .trustedDeviceCredential
    }

    public func canonicalFields() throws -> [SecretSyncCanonicalField] {
        var fields = try enrollmentFields()
        if let authority = enrollmentProof.trustedDeviceAuthority {
            fields.append(
                SecretSyncCanonicalField(tag: 12, value: authority.signature)
            )
        }
        return fields
    }

    /// Bytes an enrollment authority signs to bind the candidate identity,
    /// lifecycle state, both public-key roles, and proof-of-possession.
    public func enrollmentSigningBytes() throws -> Data {
        try SecretSyncCanonicalEncoding.encode(
            domain: .trustedDeviceCredential,
            fields: enrollmentFields()
        )
    }

    private func enrollmentFields() throws -> [SecretSyncCanonicalField] {
        [
            SecretSyncCanonicalField(
                tag: 1,
                value: SecretSyncCanonicalValue.uuid(deviceID.rawValue)
            ),
            SecretSyncCanonicalField(
                tag: 2,
                value: SecretSyncCanonicalValue.uuid(credentialID.rawValue)
            ),
            SecretSyncCanonicalField(
                tag: 3,
                value: SecretSyncCanonicalValue.uint16(credentialVersion)
            ),
            SecretSyncCanonicalField(
                tag: 4,
                value: SecretSyncCanonicalValue.string(status.rawValue)
            ),
            SecretSyncCanonicalField(
                tag: 5,
                value: SecretSyncCanonicalValue.string(
                    signingPublicKey.algorithmIdentifier
                )
            ),
            SecretSyncCanonicalField(tag: 6, value: signingPublicKey.keyIdentifier),
            SecretSyncCanonicalField(tag: 7, value: signingPublicKey.publicKeyBytes),
            SecretSyncCanonicalField(
                tag: 8,
                value: SecretSyncCanonicalValue.string(
                    keyAgreementPublicKey.algorithmIdentifier
                )
            ),
            SecretSyncCanonicalField(
                tag: 9,
                value: keyAgreementPublicKey.keyIdentifier
            ),
            SecretSyncCanonicalField(
                tag: 10,
                value: keyAgreementPublicKey.publicKeyBytes
            ),
            SecretSyncCanonicalField(
                tag: 11,
                value: try enrollmentProof.canonicalBytes()
            ),
        ]
    }
}
