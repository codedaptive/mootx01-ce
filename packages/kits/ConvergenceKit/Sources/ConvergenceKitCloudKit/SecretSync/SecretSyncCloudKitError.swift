// SecretSyncCloudKitError.swift
//
// SecretSync CloudKit transport errors.

/// Fail-closed CloudKit transport errors. Cases intentionally carry no user
/// content, record bytes, key material, or authorization explanation.
public enum SecretSyncCloudKitError: Error, Sendable, Equatable {
    case unsupportedRecordType
    case digestComputationFailed
    case digestMismatch
    case recordTooLarge
    case canonicalSchemaViolation
    case invalidRecordIdentity
    case invalidFieldSchema
    case immutableCollision
    case incompleteModifyResults
    case invalidWriteBatch
}
