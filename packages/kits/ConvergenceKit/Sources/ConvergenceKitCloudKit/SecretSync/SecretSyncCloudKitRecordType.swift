// SecretSyncCloudKitRecordType.swift
//
// The SecretSync v1 CloudKit record types and their canonical domains.

import ConvergenceKit

/// Frozen CloudKit record vocabulary for SecretSync schema version 1.
public enum SecretSyncCloudKitRecordType: String, CaseIterable, Sendable {
    case deviceCredential = "SSDeviceCredentialV1"
    case deviceEnrollmentProof = "SSDeviceEnrollmentProofV1"
    case deviceTrustRecord = "SSDeviceTrustRecordV1"
    case scopeSnapshot = "SSScopeSnapshotV1"
    case policyEpoch = "SSPolicyEpochV1"
    case signedPolicyEpoch = "SSSignedPolicyEpochV1"
    case recipientEnvelope = "SSRecipientEnvelopeV1"
    case recoveryEnvelope = "SSRecoveryEnvelopeV1"
    case fullLossRecoveryAuthorization = "SSFullLossRecoveryAuthorizationV1"
    case purgeRequirement = "SSPurgeRequirementV1"
    case purgeReceipt = "SSPurgeReceiptV1"
    case transitionCommit = "SSTransitionCommitV1"
    case controlRecords = "SSControlRecordsV1"
    case freshnessCommitment = "SSFreshnessCommitmentV1"
    case scopeHead = "SSScopeHeadV1"
    case sealedPayload = "SSSealedPayloadV1"

    /// Canonical domain whose bytes this record type may carry.
    /// `SSScopeHeadV1` is the sole mutable transport record and therefore has
    /// no canonical immutable document.
    public var canonicalDomain: SecretSyncCanonicalDomain? {
        switch self {
        case .deviceCredential: .trustedDeviceCredential
        case .deviceEnrollmentProof: .deviceEnrollmentProof
        case .deviceTrustRecord: .deviceTrustRecord
        case .scopeSnapshot: .secretScopeSnapshot
        case .policyEpoch: .secretPolicyEpoch
        case .signedPolicyEpoch: .signedSecretPolicyEpoch
        case .recipientEnvelope: .recipientKeyEnvelope
        case .recoveryEnvelope: .recoveryEnvelope
        case .fullLossRecoveryAuthorization: .fullLossRecoveryAuthorization
        case .purgeRequirement: .purgeRequirement
        case .purgeReceipt: .purgeReceipt
        case .transitionCommit: .secretTransitionCommit
        case .controlRecords: .secretControlRecords
        case .freshnessCommitment: .bootstrapFreshnessCommitment
        case .sealedPayload: .sealedPayload
        case .scopeHead: nil
        }
    }

    /// Whether this record is immutable and content-addressed.
    public var isImmutable: Bool { self != .scopeHead }
}
