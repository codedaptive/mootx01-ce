import Foundation

/// Explicit fail-closed outcomes for pure Secret policy validation.
public enum SecretPolicyValidationError: Error, Sendable, Equatable {
    case enrollmentChallengeMismatch
    case enrollmentAuthorityMismatch
    case signerNotTrusted
    case duplicateTrustedCredential
    case duplicateTrustRecord
    case trustedDeviceMismatch
    case trustRecordNotEffective
    case trustRecordSetMismatch
    case staleTrustRecord
    case revokedCredentialReplay
    case recipientNotTrusted
    case signatureRejected
    case digestMismatch(domain: SecretSyncCanonicalDomain)
    case lowerEpoch
    case sameEpochFork
    case replayedHead
    case wrongPredecessor
    case samePredecessorForkDecisionRequired
    case scopeMismatch
    case generationMismatch
    case generationNotRotated
    case policyMismatch
    case recipientSetMismatch
    case recoveryMismatch
    case recoveryAuthorizationUnexpected
    case recoveryAuthorizationMismatch
    case fullLossRecoveryCurrentAuthorityMissing
    case fullLossRecoveryChallengeExpired
    case fullLossRecoveryProofRejected
    case fullLossRecoveryCandidateMismatch
    case fullLossRecoveryTrustMismatch
    case fullLossRecoveryPurgeMismatch
    case incompletePurgeReceipts
    case purgeCoverageMismatch
    case stagedStateRequired
    case currentHeadNotCommitted
    case staleExternalFreshness
    case externalFreshnessFork
    case referenceMismatch(field: String)
}
