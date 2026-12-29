import Foundation

extension SecretPolicyValidator {
    static func validateReferences(
        records: SecretControlRecords,
        commit: SecretTransitionCommit,
        currentSnapshot: SecretControlSnapshot?,
        credentialsByID: [DeviceCredentialID: TrustedDeviceCredential],
        trustRecordsByID: [DeviceCredentialID: DeviceTrustRecord]
    ) throws {
        let policy = records.signedPolicy.policy
        guard
            policy.epoch == commit.policyEpoch,
            records.signedPolicy.recordDigest == commit.policyDigest
        else {
            throw SecretPolicyValidationError.policyMismatch
        }
        guard
            policy.scopeSnapshot.scopeID == commit.scopeID,
            policy.scopeSnapshot.snapshotDigest == commit.scopeSnapshotDigest
        else {
            throw SecretPolicyValidationError.scopeMismatch
        }
        guard policy.generationID == commit.generationID else {
            throw SecretPolicyValidationError.generationMismatch
        }
        if let currentSnapshot {
            guard
                policy.predecessorPolicyDigest
                    == currentSnapshot.commit.policyDigest
            else {
                throw SecretPolicyValidationError.wrongPredecessor
            }
        }

        let payload = records.sealedPayload
        guard
            payload.recordDigest == commit.sealedPayloadDigest,
            payload.scopeID == commit.scopeID,
            payload.scopeSnapshotDigest == commit.scopeSnapshotDigest,
            payload.policyEpoch == commit.policyEpoch,
            payload.policyDigest == commit.policyDigest,
            payload.generationID == commit.generationID
        else {
            throw SecretPolicyValidationError.referenceMismatch(
                field: "sealedPayload"
            )
        }

        let recipientIDs = records.recipientEnvelopes
            .map(\.recipientCredentialID)
            .sorted {
                $0.rawValue.uuidString.lowercased()
                    < $1.rawValue.uuidString.lowercased()
            }
        guard recipientIDs == policy.authorizedRecipientCredentialIDs else {
            throw SecretPolicyValidationError.recipientSetMismatch
        }
        guard
            records.recipientEnvelopes.map(\.recordDigest)
                == commit.recipientEnvelopeDigests
        else {
            throw SecretPolicyValidationError.referenceMismatch(
                field: "recipientEnvelopeDigests"
            )
        }
        guard records.recoveryAuthorization?.recordDigest
                == commit.recoveryAuthorizationDigest
        else {
            throw SecretPolicyValidationError.recoveryAuthorizationMismatch
        }
        for envelope in records.recipientEnvelopes {
            try validateRecipientTrust(
                envelope.recipientCredentialID,
                at: commit.policyEpoch,
                credentialsByID: credentialsByID,
                trustRecordsByID: trustRecordsByID
            )
            guard
                envelope.scopeID == commit.scopeID,
                envelope.scopeSnapshotDigest == commit.scopeSnapshotDigest,
                envelope.policyEpoch == commit.policyEpoch,
                envelope.policyDigest == commit.policyDigest,
                envelope.generationID == commit.generationID
            else {
                throw SecretPolicyValidationError.referenceMismatch(
                    field: "recipientEnvelope"
                )
            }
        }

        try validateRecovery(records: records, commit: commit)
        try validatePurge(
            records: records,
            commit: commit,
            currentSnapshot: currentSnapshot
        )
    }

    private static func validateRecipientTrust(
        _ id: DeviceCredentialID,
        at policyEpoch: UInt64,
        credentialsByID: [DeviceCredentialID: TrustedDeviceCredential],
        trustRecordsByID: [DeviceCredentialID: DeviceTrustRecord]
    ) throws {
        guard
            let credential = credentialsByID[id],
            credential.status == .active,
            let trustRecord = trustRecordsByID[id],
            trustRecord.trustState == .trusted
        else {
            throw SecretPolicyValidationError.recipientNotTrusted
        }
        guard trustRecord.deviceID == credential.deviceID else {
            throw SecretPolicyValidationError.trustedDeviceMismatch
        }
        guard trustRecord.effectivePolicyEpoch <= policyEpoch else {
            throw SecretPolicyValidationError.trustRecordNotEffective
        }
    }

    private static func validateRecovery(
        records: SecretControlRecords,
        commit: SecretTransitionCommit
    ) throws {
        switch (
            records.signedPolicy.policy.recoveryRecipient,
            records.recoveryEnvelope,
            commit.recoveryEnvelopeDigest
        ) {
        case (nil, nil, nil):
            return
        case let (.some(descriptor), .some(envelope), .some(digest)):
            guard
                descriptor.recoveryRecipientID == envelope.recoveryRecipientID,
                envelope.recordDigest == digest,
                envelope.scopeID == commit.scopeID,
                envelope.scopeSnapshotDigest == commit.scopeSnapshotDigest,
                envelope.policyEpoch == commit.policyEpoch,
                envelope.policyDigest == commit.policyDigest,
                envelope.generationID == commit.generationID,
                envelope.usage == .breakGlassRecoveryOnly
            else {
                throw SecretPolicyValidationError.recoveryMismatch
            }
        default:
            throw SecretPolicyValidationError.recoveryMismatch
        }
    }
}
