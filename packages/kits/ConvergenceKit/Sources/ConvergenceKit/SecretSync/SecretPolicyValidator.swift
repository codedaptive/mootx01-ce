import Foundation

/// Pure admission validator for immutable policy and transition records.
public enum SecretPolicyValidator {
    public static func validateEnrollment(
        _ candidate: TrustedDeviceCredential,
        expectedChallengeID: UUID,
        authorityCredential: TrustedDeviceCredential,
        signatureVerifier: any SecretSignatureVerifying
    ) throws {
        guard candidate.enrollmentProof.challengeID == expectedChallengeID else {
            throw SecretPolicyValidationError.enrollmentChallengeMismatch
        }
        guard
            let authority = candidate.enrollmentProof.trustedDeviceAuthority,
            authority.credentialID == authorityCredential.credentialID,
            authorityCredential.status == .active
        else {
            throw SecretPolicyValidationError.enrollmentAuthorityMismatch
        }
        guard try signatureVerifier.verify(
            signature: authority.signature,
            canonicalBytes: candidate.enrollmentSigningBytes(),
            signingPublicKey: authorityCredential.signingPublicKey
        ) else {
            throw SecretPolicyValidationError.signatureRejected
        }
    }

    public static func validateMonotonicTransition(
        currentHead: SecretTransitionCommit?,
        candidate: SecretTransitionCommit,
        knownCompetingChildDigests: [SecretRecordDigest]
    ) throws {
        if let currentHead {
            guard candidate.scopeID == currentHead.scopeID else {
                throw SecretPolicyValidationError.scopeMismatch
            }
            if candidate.policyEpoch < currentHead.policyEpoch {
                throw SecretPolicyValidationError.lowerEpoch
            }
            if candidate.policyEpoch == currentHead.policyEpoch {
                if candidate.recordDigest == currentHead.recordDigest {
                    throw SecretPolicyValidationError.replayedHead
                }
                throw SecretPolicyValidationError.sameEpochFork
            }
            guard candidate.predecessorCommitDigest == currentHead.recordDigest else {
                throw SecretPolicyValidationError.wrongPredecessor
            }
            guard candidate.generationID != currentHead.generationID else {
                throw SecretPolicyValidationError.generationNotRotated
            }
        }

        if knownCompetingChildDigests.contains(where: {
            $0 != candidate.recordDigest
        }) {
            throw SecretPolicyValidationError
                .samePredecessorForkDecisionRequired
        }
    }

    public static func validateBootstrapFreshness(
        localCommit: SecretTransitionCommit,
        against external: SecretBootstrapFreshnessCommitment
    ) throws {
        guard localCommit.scopeID == external.scopeID else {
            throw SecretPolicyValidationError.scopeMismatch
        }
        guard localCommit.policyEpoch == external.latestPolicyEpoch else {
            throw SecretPolicyValidationError.staleExternalFreshness
        }
        guard localCommit.headIdentityMatches(external.headCommitDigest) else {
            throw SecretPolicyValidationError.externalFreshnessFork
        }
        guard localCommit.policyDigest == external.policyDigest else {
            throw SecretPolicyValidationError.policyMismatch
        }
    }

    /// Rejects rollback, equivocation, and re-trust of a revoked credential
    /// across two already-authenticated trust-record snapshots.
    public static func validateTrustRecordTransition(
        current: [DeviceTrustRecord],
        candidate: [DeviceTrustRecord]
    ) throws {
        func indexed(
            _ records: [DeviceTrustRecord]
        ) throws -> [DeviceCredentialID: DeviceTrustRecord] {
            var result: [DeviceCredentialID: DeviceTrustRecord] = [:]
            for record in records {
                guard result[record.credentialID] == nil else {
                    throw SecretPolicyValidationError.duplicateTrustRecord
                }
                result[record.credentialID] = record
            }
            return result
        }
        try validateTrustMonotonicity(
            current: indexed(current),
            candidate: indexed(candidate)
        )
    }
}
