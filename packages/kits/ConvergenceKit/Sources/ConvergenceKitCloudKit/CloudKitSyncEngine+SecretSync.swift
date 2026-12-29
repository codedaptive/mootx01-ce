// CloudKitSyncEngine+SecretSync.swift
//
// CloudKitSyncEngine's SecretSync control-store surface: policy append, advance,
// recovery cancel, head read and freshness transport reads.

import ConvergenceKit

extension CloudKitSyncEngine {

    /// Append one complete staged immutable policy graph.
    public func appendSecretSyncStagedPolicy(
        _ entry: SecretPolicyStoreEntry
    ) async throws {
        try await stateActor.secretSyncPolicyStore().appendStagedPolicy(entry)
    }

    /// Advance one scope head from a core validator-produced precondition.
    public func advanceSecretSyncPolicy(
        _ precondition: SecretPolicyAdvancePrecondition
    ) async throws -> SecretPolicyAdvanceResult {
        try await stateActor.secretSyncPolicyStore()
            .compareAndAdvance(precondition)
    }

    /// Cancel a full-loss recovery before its final head write is issued.
    public func cancelSecretSyncRecoveryPolicyAdvance(
        _ precondition: SecretPolicyAdvancePrecondition
    ) async throws -> SecretRecoveryAdvanceCancellationResult {
        try await stateActor.secretSyncPolicyStore()
            .cancelRecoveryAdvance(precondition)
    }

    /// Read the exact current transport head without treating it as authority.
    public func secretSyncPolicyHead(
        for scopeID: SecretScopeID
    ) async throws -> SecretPolicyStoreHead? {
        try await stateActor.secretSyncPolicyStore().policyHead(for: scopeID)
    }

    /// Resolve normal-path freshness from an explicit protected or peer source.
    public func secretSyncNormalPathCommitment(
        for scopeID: SecretScopeID,
        authority: SecretSyncFreshnessAuthority
    ) async throws -> SecretBootstrapFreshnessCommitment {
        try await stateActor.secretSyncFreshnessTransport()
            .normalPathCommitment(for: scopeID, authority: authority)
    }

    /// Read a CloudKit-current candidate for recovery. It carries no authority.
    public func secretSyncRecoveryTransportCandidate(
        for scopeID: SecretScopeID
    ) async throws -> SecretSyncRecoveryTransportCandidate {
        try await stateActor.secretSyncFreshnessTransport()
            .recoveryTransportCandidate(for: scopeID)
    }
}
