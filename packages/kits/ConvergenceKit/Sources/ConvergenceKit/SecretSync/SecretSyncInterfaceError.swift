import Foundation

/// Fail-closed validation errors for SecretSync interface records.
public enum SecretSyncInterfaceError: Error, Sendable, Equatable {
    case invalidPolicyEpoch
    case duplicateCredentialID
    case unapprovedCredentialStatus
    case trustSnapshotEpochMismatch
    case trustedGroupContainsUnapprovedCredential
    case trustRecordMismatch
    case invalidPolicyAdvancePrecondition
    case invalidPolicyStoreEntry
    case invalidPurgeReceipt
    case admissionWouldBypassPendingPurge
    case generationReuse
    case recoveryRecipientMismatch
}
