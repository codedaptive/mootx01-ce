import Foundation

/// Immutable policy-store value retaining one commit and its referenced records.
///
/// The entry keeps the signed transition certificate beside its complete
/// control and policy-referenced trust-record sets, including revoked
/// tombstones. Full transition validation separately requires the current
/// snapshot, trusted credentials, competing-child knowledge, external
/// freshness, a digester, and a signature verifier.
public struct SecretPolicyStoreEntry: Sendable, Hashable {
    public let commit: SecretTransitionCommit
    public let records: SecretControlRecords
    public let credentials: [TrustedDeviceCredential]
    public let trustRecords: [DeviceTrustRecord]

    public init(
        commit: SecretTransitionCommit,
        records: SecretControlRecords,
        credentials: [TrustedDeviceCredential],
        trustRecords: [DeviceTrustRecord],
        digester: any SecretSyncDigesting
    ) throws {
        let policy = records.signedPolicy.policy
        let sortedCredentials = credentials.sorted {
            $0.credentialID.rawValue.uuidString.lowercased()
                < $1.credentialID.rawValue.uuidString.lowercased()
        }
        let sortedTrustRecords = trustRecords.sorted {
            $0.recordDigest.bytes.lexicographicallyPrecedes(
                $1.recordDigest.bytes
            )
        }
        var credentialDigestsByID: [
            DeviceCredentialID: SecretRecordDigest
        ] = [:]
        for credential in sortedCredentials {
            guard credentialDigestsByID[credential.credentialID] == nil else {
                throw SecretSyncInterfaceError.invalidPolicyStoreEntry
            }
            credentialDigestsByID[credential.credentialID] = try digester.digest(
                canonicalBytes: credential.canonicalBytes()
            )
        }
        guard
            records.state != .rejected,
            sortedCredentials.count == sortedTrustRecords.count,
            Set(sortedCredentials.map(\.credentialID))
                == Set(sortedTrustRecords.map(\.credentialID)),
            sortedTrustRecords.allSatisfy({ record in
                credentialDigestsByID[record.credentialID]
                    == record.credentialDigest
            }),
            sortedTrustRecords.map(\.recordDigest)
                == policy.trustedDeviceRecordDigests,
            commit.scopeID == policy.scopeSnapshot.scopeID,
            commit.policyEpoch == policy.epoch,
            commit.policyDigest == records.signedPolicy.recordDigest,
            commit.scopeSnapshotDigest == policy.scopeSnapshot.snapshotDigest,
            commit.generationID == policy.generationID,
            commit.sealedPayloadDigest == records.sealedPayload.recordDigest,
            commit.recipientEnvelopeDigests
                == records.recipientEnvelopes.map(\.recordDigest),
            commit.recoveryEnvelopeDigest
                == records.recoveryEnvelope?.recordDigest,
            commit.purgeRequirementDigests
                == records.purgeRequirements.map(\.recordDigest),
            commit.purgeReceiptDigests
                == records.purgeReceipts.map(\.recordDigest),
            commit.recoveryAuthorizationDigest
                == records.recoveryAuthorization?.recordDigest
        else {
            throw SecretSyncInterfaceError.invalidPolicyStoreEntry
        }
        self.commit = commit
        self.records = records
        self.credentials = sortedCredentials
        self.trustRecords = sortedTrustRecords
    }
}
