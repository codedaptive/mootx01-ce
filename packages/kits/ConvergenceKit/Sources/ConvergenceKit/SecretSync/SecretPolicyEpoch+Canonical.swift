import Foundation

extension SecretPolicyEpoch {
    public var canonicalDomain: SecretSyncCanonicalDomain {
        .secretPolicyEpoch
    }

    public func canonicalFields() throws -> [SecretSyncCanonicalField] {
        var fields = [
            SecretSyncCanonicalField(
                tag: 1,
                value: SecretSyncCanonicalValue.uint16(schemaVersion)
            ),
            SecretSyncCanonicalField(
                tag: 2,
                value: SecretSyncCanonicalValue.uint64(epoch)
            ),
            SecretSyncCanonicalField(
                tag: 4,
                value: try scopeSnapshot.canonicalBytes()
            ),
            SecretSyncCanonicalField(
                tag: 5,
                value: scopeSnapshot.snapshotDigest.bytes
            ),
            SecretSyncCanonicalField(
                tag: 6,
                value: SecretSyncCanonicalValue.uuid(generationID.rawValue)
            ),
            SecretSyncCanonicalField(
                tag: 7,
                value: try SecretSyncCanonicalValue.sequence(
                    authorizedRecipientCredentialIDs.map {
                        SecretSyncCanonicalValue.uuid($0.rawValue)
                    }
                )
            ),
            SecretSyncCanonicalField(
                tag: 8,
                value: try SecretSyncCanonicalValue.sequence(
                    trustedDeviceRecordDigests.map(\.bytes)
                )
            ),
            SecretSyncCanonicalField(
                tag: 10,
                value: SecretSyncCanonicalValue.uuid(signerCredentialID.rawValue)
            ),
        ]
        if let predecessorPolicyDigest {
            fields.append(
                SecretSyncCanonicalField(
                    tag: 3,
                    value: predecessorPolicyDigest.bytes
                )
            )
        }
        if let recoveryRecipient {
            fields.append(
                SecretSyncCanonicalField(
                    tag: 9,
                    value: try recoveryRecipient.canonicalValue()
                )
            )
        }
        return fields
    }
}
