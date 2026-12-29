// Structural binding checks across one reconstructed policy graph.

import CloudKit
import ConvergenceKit
import Foundation

extension SecretSyncCloudKitPolicyStore {
    func validateStructuralBindings(
        commit: SecretTransitionCommit,
        signedPolicy: SignedSecretPolicyEpoch,
        payload: SealedPayload,
        recipients: [RecipientKeyEnvelope],
        recovery: RecoveryEnvelope?,
        purgeRequirements: [PurgeRequirement],
        purgeReceipts: [SignedPurgeReceipt],
        recoveryAuthorization: FullLossRecoveryAuthorization?,
        credentials: [TrustedDeviceCredential],
        trustRecords: [DeviceTrustRecord]
    ) throws {
        let policy = signedPolicy.policy
        guard commit.recoveryAuthorizationDigest
                == recoveryAuthorization?.recordDigest,
              commit.signerCredentialID == policy.signerCredentialID,
              payload.scopeID == commit.scopeID,
              payload.scopeSnapshotDigest == commit.scopeSnapshotDigest,
              payload.policyEpoch == commit.policyEpoch,
              payload.policyDigest == commit.policyDigest,
              payload.generationID == commit.generationID else {
            throw SecretSyncCloudKitPolicyStoreError.referenceMismatch
        }
        let recipientIDs = recipients.map(\.recipientCredentialID).sorted {
            $0.rawValue.uuidString.lowercased()
                < $1.rawValue.uuidString.lowercased()
        }
        guard recipientIDs == policy.authorizedRecipientCredentialIDs,
              recipients.allSatisfy({ envelope in
                  envelope.scopeID == commit.scopeID
                    && envelope.scopeSnapshotDigest
                        == commit.scopeSnapshotDigest
                    && envelope.policyEpoch == commit.policyEpoch
                    && envelope.policyDigest == commit.policyDigest
                    && envelope.generationID == commit.generationID
              }) else {
            throw SecretSyncCloudKitPolicyStoreError.referenceMismatch
        }
        switch (policy.recoveryRecipient, recovery) {
        case (nil, nil):
            break
        case let (.some(descriptor), .some(envelope)):
            guard descriptor.recoveryRecipientID
                    == envelope.recoveryRecipientID,
                  envelope.scopeID == commit.scopeID,
                  envelope.scopeSnapshotDigest == commit.scopeSnapshotDigest,
                  envelope.policyEpoch == commit.policyEpoch,
                  envelope.policyDigest == commit.policyDigest,
                  envelope.generationID == commit.generationID else {
                throw SecretSyncCloudKitPolicyStoreError.referenceMismatch
            }
        default:
            throw SecretSyncCloudKitPolicyStoreError.referenceMismatch
        }
        let fullLossRecovery = recoveryAuthorization != nil
        guard (fullLossRecovery ? purgeReceipts.isEmpty
                : purgeRequirements.count == purgeReceipts.count),
              purgeRequirements.allSatisfy({ requirement in
                  requirement.scopeID == commit.scopeID
                    && requirement.policyEpoch == commit.policyEpoch
                    && requirement.policyDigest == commit.policyDigest
                    && requirement.replacementGenerationID
                        == commit.generationID
              }) else {
            throw SecretSyncCloudKitPolicyStoreError.referenceMismatch
        }
        let requirements = Dictionary(
            uniqueKeysWithValues: purgeRequirements.map {
                ($0.recordDigest, $0)
            }
        )
        guard purgeReceipts.allSatisfy({ receipt in
            guard let requirement = requirements[receipt.requirementDigest]
            else { return false }
            return receipt.status == .completed
                && receipt.coveredCategories == requirement.requiredCategories
                && receipt.scopeID == requirement.scopeID
                && receipt.policyEpoch == requirement.policyEpoch
                && receipt.policyDigest == requirement.policyDigest
                && receipt.supersededGenerationID
                    == requirement.supersededGenerationID
                && receipt.replacementGenerationID
                    == requirement.replacementGenerationID
                && receipt.respondingCredentialID
                    == requirement.targetCredentialID
                && receipt.signerCredentialID
                    == receipt.respondingCredentialID
        }) else {
            throw SecretSyncCloudKitPolicyStoreError.referenceMismatch
        }
        if let recoveryAuthorization {
            let intent = recoveryAuthorization.intent
            let semantics = intent.candidateSemantics
            let credentialDigests = try credentials.map {
                try digester.digest(canonicalBytes: $0.canonicalBytes())
            }.sorted { $0.bytes.lexicographicallyPrecedes($1.bytes) }
            let trustDigests = trustRecords.map(\.recordDigest).sorted {
                $0.bytes.lexicographicallyPrecedes($1.bytes)
            }
            guard
                intent.scopeID == commit.scopeID,
                intent.candidatePolicyEpoch == commit.policyEpoch,
                intent.candidateGenerationID == commit.generationID,
                intent.candidateSignedPolicyDigest == commit.policyDigest,
                intent.recoveryEnvelopeDigest == commit.recoveryEnvelopeDigest,
                intent.replacementCredentialID == commit.signerCredentialID,
                intent.replacementCredentialID == policy.signerCredentialID,
                intent.replacementRecoveryRecipient == policy.recoveryRecipient,
                semantics.scopeSnapshotDigest == commit.scopeSnapshotDigest,
                semantics.signedPolicyDigest == signedPolicy.recordDigest,
                semantics.sealedPayloadDigest == payload.recordDigest,
                semantics.recipientEnvelopeDigests
                    == recipients.map(\.recordDigest),
                semantics.recoveryEnvelopeDigest == recovery?.recordDigest,
                semantics.purgeRequirementDigests
                    == purgeRequirements.map(\.recordDigest),
                semantics.purgeReceiptDigests.isEmpty,
                semantics.credentialDigests == credentialDigests,
                semantics.trustRecordDigests == trustDigests
            else {
                throw SecretSyncCloudKitPolicyStoreError.referenceMismatch
            }
        }
    }
}
