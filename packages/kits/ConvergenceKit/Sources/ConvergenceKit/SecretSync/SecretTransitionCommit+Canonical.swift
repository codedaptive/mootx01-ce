import Foundation

extension SecretTransitionCommit {
    public var canonicalDomain: SecretSyncCanonicalDomain {
        .secretTransitionCommit
    }

    public func canonicalFields() throws -> [SecretSyncCanonicalField] {
        try unsignedFields()
            + [SecretSyncCanonicalField(tag: 14, value: signature)]
    }

    public func signingBytes() throws -> Data {
        try SecretSyncCanonicalEncoding.encode(
            domain: .secretTransitionCommit,
            fields: unsignedFields()
        )
    }

    private func unsignedFields() throws -> [SecretSyncCanonicalField] {
        var fields = [
            SecretSyncCanonicalField(
                tag: 1,
                value: SecretSyncCanonicalValue.uuid(scopeID.rawValue)
            ),
            SecretSyncCanonicalField(
                tag: 2,
                value: SecretSyncCanonicalValue.uint64(policyEpoch)
            ),
            SecretSyncCanonicalField(tag: 4, value: policyDigest.bytes),
            SecretSyncCanonicalField(tag: 5, value: scopeSnapshotDigest.bytes),
            SecretSyncCanonicalField(
                tag: 6,
                value: SecretSyncCanonicalValue.uuid(generationID.rawValue)
            ),
            SecretSyncCanonicalField(tag: 7, value: sealedPayloadDigest.bytes),
            SecretSyncCanonicalField(
                tag: 8,
                value: try SecretSyncCanonicalValue.sequence(
                    recipientEnvelopeDigests.map(\.bytes)
                )
            ),
            SecretSyncCanonicalField(
                tag: 10,
                value: try SecretSyncCanonicalValue.sequence(
                    purgeRequirementDigests.map(\.bytes)
                )
            ),
            SecretSyncCanonicalField(
                tag: 11,
                value: try SecretSyncCanonicalValue.sequence(
                    purgeReceiptDigests.map(\.bytes)
                )
            ),
            SecretSyncCanonicalField(
                tag: 12,
                value: SecretSyncCanonicalValue.uuid(signerCredentialID.rawValue)
            ),
        ]
        if let predecessorCommitDigest {
            fields.append(
                SecretSyncCanonicalField(
                    tag: 3,
                    value: predecessorCommitDigest.bytes
                )
            )
        }
        if let recoveryEnvelopeDigest {
            fields.append(
                SecretSyncCanonicalField(
                    tag: 9,
                    value: recoveryEnvelopeDigest.bytes
                )
            )
        }
        if let recoveryAuthorizationDigest {
            fields.append(
                SecretSyncCanonicalField(
                    tag: 13,
                    value: recoveryAuthorizationDigest.bytes
                )
            )
        }
        return fields
    }
}
