import Foundation

extension SignedPurgeReceipt {
    public var canonicalDomain: SecretSyncCanonicalDomain {
        .purgeReceipt
    }

    public func canonicalFields() throws -> [SecretSyncCanonicalField] {
        try unsignedFields()
            + [SecretSyncCanonicalField(tag: 11, value: signature)]
    }

    public func signingBytes() throws -> Data {
        try SecretSyncCanonicalEncoding.encode(
            domain: .purgeReceipt,
            fields: unsignedFields()
        )
    }

    private func unsignedFields() throws -> [SecretSyncCanonicalField] {
        [
            SecretSyncCanonicalField(tag: 1, value: requirementDigest.bytes),
            SecretSyncCanonicalField(
                tag: 2,
                value: SecretSyncCanonicalValue.uuid(scopeID.rawValue)
            ),
            SecretSyncCanonicalField(
                tag: 3,
                value: SecretSyncCanonicalValue.uint64(policyEpoch)
            ),
            SecretSyncCanonicalField(
                tag: 4,
                value: policyDigest.bytes
            ),
            SecretSyncCanonicalField(
                tag: 5,
                value: SecretSyncCanonicalValue.uuid(
                    supersededGenerationID.rawValue
                )
            ),
            SecretSyncCanonicalField(
                tag: 6,
                value: SecretSyncCanonicalValue.uuid(
                    replacementGenerationID.rawValue
                )
            ),
            SecretSyncCanonicalField(
                tag: 7,
                value: SecretSyncCanonicalValue.uuid(
                    respondingCredentialID.rawValue
                )
            ),
            SecretSyncCanonicalField(
                tag: 8,
                value: try SecretSyncCanonicalValue.sequence(
                    coveredCategories.map {
                        SecretSyncCanonicalValue.string($0.rawValue)
                    }
                )
            ),
            SecretSyncCanonicalField(
                tag: 9,
                value: SecretSyncCanonicalValue.string(status.rawValue)
            ),
            SecretSyncCanonicalField(
                tag: 10,
                value: SecretSyncCanonicalValue.uuid(signerCredentialID.rawValue)
            ),
        ]
    }
}
