import Foundation

extension SecretControlRecords {
    public var canonicalDomain: SecretSyncCanonicalDomain {
        .secretControlRecords
    }

    public func canonicalFields() throws -> [SecretSyncCanonicalField] {
        var fields = [
            SecretSyncCanonicalField(
                tag: 1,
                value: SecretSyncCanonicalValue.string(state.rawValue)
            ),
            SecretSyncCanonicalField(
                tag: 2,
                value: signedPolicy.recordDigest.bytes
            ),
            SecretSyncCanonicalField(
                tag: 3,
                value: sealedPayload.recordDigest.bytes
            ),
            SecretSyncCanonicalField(
                tag: 4,
                value: try SecretSyncCanonicalValue.sequence(
                    recipientEnvelopes.map(\.recordDigest.bytes)
                )
            ),
            SecretSyncCanonicalField(
                tag: 6,
                value: try SecretSyncCanonicalValue.sequence(
                    purgeRequirements.map(\.recordDigest.bytes)
                )
            ),
            SecretSyncCanonicalField(
                tag: 7,
                value: try SecretSyncCanonicalValue.sequence(
                    purgeReceipts.map(\.recordDigest.bytes)
                )
            ),
        ]
        if let recoveryEnvelope {
            fields.append(
                SecretSyncCanonicalField(
                    tag: 5,
                    value: recoveryEnvelope.recordDigest.bytes
                )
            )
        }
        if let recoveryAuthorization {
            fields.append(
                SecretSyncCanonicalField(
                    tag: 8,
                    value: recoveryAuthorization.recordDigest.bytes
                )
            )
        }
        return fields
    }
}
