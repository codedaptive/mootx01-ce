// Head compare-and-advance for SecretSyncCloudKitPolicyStore, with stale
// head resolution and recovery cancellation.

import CloudKit
import ConvergenceKit
import Foundation

extension SecretSyncCloudKitPolicyStore {
    public func compareAndAdvance(
        _ precondition: SecretPolicyAdvancePrecondition
    ) async throws -> SecretPolicyAdvanceResult {
        // The unforgeable core precondition proves validation, while this
        // reconstruction proves that the exact candidate graph reached
        // CloudKit before its mutable head can reference it.
        let staged = try await reconstructPolicy(
            commitDigest: precondition.candidateHead.commitDigest,
            state: .staged
        )
        guard staged == precondition.candidateEntry else {
            throw SecretSyncCloudKitPolicyStoreError.referenceMismatch
        }
        switch try await headCAS.attempt(precondition) {
        case .advanced(let head):
            return .advanced(head)
        case .stale(let current):
            return try await resolveStale(
                current: current,
                precondition: precondition
            )
        }
    }

    /// Cancel a recovery capability before its final head CAS is issued.
    public func cancelRecoveryAdvance(
        _ precondition: SecretPolicyAdvancePrecondition
    ) async -> SecretRecoveryAdvanceCancellationResult {
        await headCAS.cancelRecoveryAdvance(precondition)
    }

    private func resolveStale(
        current: SecretPolicyStoreHead?,
        precondition: SecretPolicyAdvancePrecondition
    ) async throws -> SecretPolicyAdvanceResult {
        guard let current else {
            throw SecretSyncCloudKitPolicyStoreError.headRollbackDetected
        }
        if current == precondition.candidateHead {
            return .advanced(current)
        }
        // A recovery capability is consumed before its one issued CAS. A
        // conflict whose refetched head is not the exact candidate terminates
        // this operation; it never enters the normal stale-tag retry path.
        if precondition.recoveryPublicationCapability != nil {
            guard current != precondition.expectedHead else {
                throw SecretSyncCloudKitPolicyStoreError
                    .conditionalWriteConflict
            }
            return .forkDetected(
                currentHead: current,
                competingCommitDigest: precondition.candidateHead.commitDigest
            )
        }
        guard current == precondition.expectedHead else {
            return .forkDetected(
                currentHead: current,
                competingCommitDigest: precondition.candidateHead.commitDigest
            )
        }

        // Reconstruct the exact immutable graph referenced by the refetched
        // logical head before retrying. This is structural revalidation only;
        // it deliberately makes no claim to rerun SecretPolicyValidator without
        // its credential, signature, competing-child, and freshness inputs.
        // The entry is built as `.staged` to match that disclaimer: it is
        // head-derived material whose authority nothing here established.
        let reconstructed = try await reconstructPolicy(
            commitDigest: current.commitDigest,
            state: .staged
        )
        guard reconstructed.commit.scopeID == current.scopeID,
              reconstructed.commit.policyEpoch == current.policyEpoch,
              reconstructed.commit.policyDigest == current.policyDigest else {
            throw SecretSyncCloudKitPolicyStoreError.referenceMismatch
        }
        let retry = try SecretPolicyAdvancePrecondition(
            expectedHead: current,
            candidateEntry: precondition.candidateEntry,
            validatedSnapshot: precondition.validatedSnapshot
        )
        switch try await headCAS.attempt(retry) {
        case .advanced(let head):
            return .advanced(head)
        case .stale(let latest):
            guard let latest else {
                throw SecretSyncCloudKitPolicyStoreError.headRollbackDetected
            }
            if latest == retry.candidateHead { return .advanced(latest) }
            return .forkDetected(
                currentHead: latest,
                competingCommitDigest: retry.candidateHead.commitDigest
            )
        }
    }
}
