import Foundation

/// Domain labels prevent a valid byte sequence for one SecretSync record kind
/// from being interpreted as another signed or content-addressed record kind.
public enum SecretSyncCanonicalDomain: String, Sendable, Codable, CaseIterable {
    case trustedDeviceCredential = "secret-sync/trusted-device-credential"
    case deviceEnrollmentProof = "secret-sync/device-enrollment-proof"
    case deviceTrustRecord = "secret-sync/device-trust-record"
    case secretScopeSnapshot = "secret-sync/secret-scope-snapshot"
    case secretPolicyEpoch = "secret-sync/secret-policy-epoch"
    case signedSecretPolicyEpoch = "secret-sync/signed-secret-policy-epoch"
    case sealedPayload = "secret-sync/sealed-payload"
    case recipientKeyEnvelope = "secret-sync/recipient-key-envelope"
    case recoveryEnvelope = "secret-sync/recovery-envelope"
    case purgeRequirement = "secret-sync/purge-requirement"
    case purgeReceipt = "secret-sync/purge-receipt"
    case secretTransitionCommit = "secret-sync/secret-transition-commit"
    case secretControlRecords = "secret-sync/secret-control-records"
    case bootstrapFreshnessCommitment = "secret-sync/bootstrap-freshness-commitment"
    case fullLossRecoveryCandidateSemantics = "secret-sync/full-loss-recovery-candidate-semantics"
    case fullLossRecoveryPossessionChallenge = "secret-sync/full-loss-recovery-possession-challenge"
    case globalRecoveryTransitionIntent = "secret-sync/global-recovery-transition-intent"
    case fullLossRecoveryAuthorization = "secret-sync/full-loss-recovery-authorization"
}
