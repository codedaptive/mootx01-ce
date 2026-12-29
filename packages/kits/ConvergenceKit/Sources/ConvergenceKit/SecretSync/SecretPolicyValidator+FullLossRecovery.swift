import Foundation

// Over 150 lines: validateFullLossRecoveryTransition is one 150-line function (153 with its doc
// comment); splitting it would be a logic edit.

extension SecretPolicyValidator {
    /// Admits one break-glass transition only when the current recovery
    /// authority, both fresh replacement keys, the exact candidate graph, and
    /// every old-device revocation agree on one atomic transcript.
    public static func validateFullLossRecoveryTransition(
        currentSnapshot: SecretControlSnapshot,
        preparedTransition: RecoveryPreparedTransition,
        knownCompetingChildDigests: [SecretRecordDigest],
        externalFreshness: SecretBootstrapFreshnessCommitment,
        appNamespace: String,
        estateID: UUID,
        nowMilliseconds: UInt64,
        digester: any SecretSyncDigesting,
        signatureVerifier: any SecretSignatureVerifying,
        recoveryVerifier: any FullLossRecoveryProofVerifying
    ) throws -> SecretControlSnapshot {
        let entry = preparedTransition.entry
        let records = entry.records
        let commit = entry.commit
        guard let authorization = records.recoveryAuthorization,
              let currentRecovery = currentSnapshot.records.signedPolicy.policy
                .recoveryRecipient else {
            throw SecretPolicyValidationError
                .fullLossRecoveryCurrentAuthorityMissing
        }
        let intent = authorization.intent

        try validateMonotonicTransition(
            currentHead: currentSnapshot.commit,
            candidate: commit,
            knownCompetingChildDigests: knownCompetingChildDigests
        )
        // Full-loss recovery proves the independently observed current head;
        // the candidate does not become fresh until its CAS succeeds.
        try validateBootstrapFreshness(
            localCommit: currentSnapshot.commit,
            against: externalFreshness
        )
        guard intent.challenge.isValid(atMilliseconds: nowMilliseconds) else {
            throw SecretPolicyValidationError.fullLossRecoveryChallengeExpired
        }
        guard
            intent.appNamespace == appNamespace,
            intent.estateID == estateID,
            intent.scopeID == currentSnapshot.commit.scopeID,
            intent.currentCommitDigest == currentSnapshot.commit.recordDigest,
            intent.currentPolicyDigest == currentSnapshot.commit.policyDigest,
            intent.currentPolicyEpoch == currentSnapshot.commit.policyEpoch,
            intent.currentGenerationID == currentSnapshot.commit.generationID,
            intent.currentRecoveryRecipient == currentRecovery,
            intent.candidatePolicyEpoch == commit.policyEpoch,
            intent.candidateGenerationID == commit.generationID,
            intent.candidateSignedPolicyDigest == commit.policyDigest,
            intent.recoveryEnvelopeDigest == commit.recoveryEnvelopeDigest,
            commit.recoveryAuthorizationDigest == authorization.recordDigest
        else {
            throw SecretPolicyValidationError.fullLossRecoveryCandidateMismatch
        }

        try validateContentAddresses(
            records: records,
            commit: commit,
            digester: digester
        )
        guard try recoveryVerifier.verifyRecoveryAuthorization(
            signature: authorization.signature,
            canonicalBytes: authorization.signingBytes(),
            signingPublicKey: currentRecovery.authorizationSigningPublicKey
        ) else {
            throw SecretPolicyValidationError.fullLossRecoveryProofRejected
        }
        guard try recoveryVerifier.verifyReplacementSigningPossession(
            proof: intent.signingPossessionProof,
            canonicalBytes: intent.signingPossessionChallengeBytes(),
            signingPublicKey: intent.replacementSigningPublicKey
        ) else {
            throw SecretPolicyValidationError.fullLossRecoveryProofRejected
        }
        guard try recoveryVerifier.verifyReplacementAgreementPossession(
            proof: intent.agreementPossessionProof,
            canonicalBytes: intent.agreementPossessionChallengeBytes(),
            agreementPublicKey: intent.replacementAgreementPublicKey
        ) else {
            throw SecretPolicyValidationError.fullLossRecoveryProofRejected
        }

        var credentialsByID: [
            DeviceCredentialID: TrustedDeviceCredential
        ] = [:]
        for credential in entry.credentials {
            guard credentialsByID.updateValue(
                credential,
                forKey: credential.credentialID
            ) == nil else {
                throw SecretPolicyValidationError.duplicateTrustedCredential
            }
        }
        let currentTrust = try validateTrustBindings(
            currentSnapshot.trustedDeviceRecords,
            expectedDigests: currentSnapshot.records.signedPolicy.policy
                .trustedDeviceRecordDigests,
            at: currentSnapshot.commit.policyEpoch,
            credentialsByID: credentialsByID,
            digester: digester
        )
        let candidateTrust = try validateTrustBindings(
            entry.trustRecords,
            expectedDigests: records.signedPolicy.policy
                .trustedDeviceRecordDigests,
            at: commit.policyEpoch,
            credentialsByID: credentialsByID,
            digester: digester
        )
        try validateTrustMonotonicity(
            current: currentTrust,
            candidate: candidateTrust
        )
        try validateFullLossRecoveryTrust(
            intent: intent,
            currentTrust: currentTrust,
            candidateTrust: candidateTrust,
            credentialsByID: credentialsByID,
            commit: commit
        )
        try validateFullLossRecoveryReferences(
            currentSnapshot: currentSnapshot,
            records: records,
            commit: commit,
            intent: intent
        )

        guard let replacement = credentialsByID[
            intent.replacementCredentialID
        ] else {
            throw SecretPolicyValidationError.fullLossRecoveryTrustMismatch
        }
        guard try signatureVerifier.verify(
            signature: records.signedPolicy.signature,
            canonicalBytes: records.signedPolicy.policy.canonicalBytes(),
            signingPublicKey: replacement.signingPublicKey
        ), try signatureVerifier.verify(
            signature: commit.signature,
            canonicalBytes: commit.signingBytes(),
            signingPublicKey: replacement.signingPublicKey
        ) else {
            throw SecretPolicyValidationError.signatureRejected
        }

        return try SecretControlSnapshot(
            commit: commit,
            records: records.committedCopy(),
            trustedDeviceRecords: entry.trustRecords
        )
    }
}
