import Foundation

extension SecretPolicyValidator {
    static func validateFullLossRecoveryReferences(
        currentSnapshot: SecretControlSnapshot,
        records: SecretControlRecords,
        commit: SecretTransitionCommit,
        intent: GlobalRecoveryTransitionIntent
    ) throws {
        let policy = records.signedPolicy.policy
        guard
            records.state == .staged,
            policy.epoch == commit.policyEpoch,
            policy.predecessorPolicyDigest
                == currentSnapshot.commit.policyDigest,
            policy.scopeSnapshot.scopeID == commit.scopeID,
            policy.scopeSnapshot.snapshotDigest == commit.scopeSnapshotDigest,
            policy.generationID == commit.generationID,
            policy.signerCredentialID == intent.replacementCredentialID,
            commit.signerCredentialID == intent.replacementCredentialID,
            policy.authorizedRecipientCredentialIDs
                == [intent.replacementCredentialID],
            policy.recoveryRecipient == intent.replacementRecoveryRecipient,
            intent.replacementRecoveryRecipient.recoveryRecipientID
                != intent.currentRecoveryRecipient.recoveryRecipientID,
            records.recipientEnvelopes.count == 1,
            records.recipientEnvelopes.first?.recipientCredentialID
                == intent.replacementCredentialID,
            records.recipientEnvelopes.map(\.recordDigest)
                == commit.recipientEnvelopeDigests,
            let recoveryEnvelope = records.recoveryEnvelope,
            recoveryEnvelope.recordDigest == commit.recoveryEnvelopeDigest,
            recoveryEnvelope.recoveryRecipientID
                == intent.replacementRecoveryRecipient.recoveryRecipientID,
            recoveryEnvelope.scopeID == commit.scopeID,
            recoveryEnvelope.scopeSnapshotDigest == commit.scopeSnapshotDigest,
            recoveryEnvelope.policyEpoch == commit.policyEpoch,
            recoveryEnvelope.policyDigest == commit.policyDigest,
            recoveryEnvelope.generationID == commit.generationID,
            records.sealedPayload.recordDigest == commit.sealedPayloadDigest,
            records.sealedPayload.scopeID == commit.scopeID,
            records.sealedPayload.scopeSnapshotDigest
                == commit.scopeSnapshotDigest,
            records.sealedPayload.policyEpoch == commit.policyEpoch,
            records.sealedPayload.policyDigest == commit.policyDigest,
            records.sealedPayload.generationID == commit.generationID
        else {
            throw SecretPolicyValidationError.fullLossRecoveryCandidateMismatch
        }

        let oldRecipients = Set(
            currentSnapshot.records.signedPolicy.policy
                .authorizedRecipientCredentialIDs
        )
        let targets = Set(records.purgeRequirements.map(\.targetCredentialID))
        guard
            records.purgeReceipts.isEmpty,
            commit.purgeReceiptDigests.isEmpty,
            targets == oldRecipients,
            records.purgeRequirements.count == oldRecipients.count,
            records.purgeRequirements.map(\.recordDigest)
                == commit.purgeRequirementDigests,
            records.purgeRequirements.allSatisfy({ requirement in
                requirement.scopeID == commit.scopeID
                    && requirement.policyEpoch == commit.policyEpoch
                    && requirement.policyDigest == commit.policyDigest
                    && requirement.supersededGenerationID
                        == currentSnapshot.commit.generationID
                    && requirement.replacementGenerationID
                        == commit.generationID
            })
        else {
            throw SecretPolicyValidationError.fullLossRecoveryPurgeMismatch
        }
    }
}
