// SecretSyncCloudKitScopeHead.swift
//
// The single mutable SecretSync CloudKit record value.

import ConvergenceKit

/// The single mutable SecretSync CloudKit record. Updates must be applied to a
/// fetched `CKRecord` so CloudKit's server change tag remains the CAS token.
public struct SecretSyncCloudKitScopeHead: Sendable, Equatable {
    public let scopeID: SecretScopeID
    public let policyEpoch: UInt64
    public let headCommitDigest: SecretRecordDigest
    public let policyDigest: SecretRecordDigest

    public init(
        scopeID: SecretScopeID,
        policyEpoch: UInt64,
        headCommitDigest: SecretRecordDigest,
        policyDigest: SecretRecordDigest
    ) throws {
        guard policyEpoch > 0 else {
            throw SecretSyncCloudKitError.invalidFieldSchema
        }
        self.scopeID = scopeID
        self.policyEpoch = policyEpoch
        self.headCommitDigest = headCommitDigest
        self.policyDigest = policyDigest
    }
}
