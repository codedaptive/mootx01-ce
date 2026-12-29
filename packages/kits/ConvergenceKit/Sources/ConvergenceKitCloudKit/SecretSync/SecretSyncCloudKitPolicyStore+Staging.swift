// Staged-policy lookup for SecretSyncCloudKitPolicyStore: the staged
// candidate at an epoch and exact reconstruction by commit digest.

import CloudKit
import ConvergenceKit
import Foundation

extension SecretSyncCloudKitPolicyStore {
    public func stagedPolicy(
        for scopeID: SecretScopeID,
        epoch: UInt64
    ) async throws -> SecretPolicyStoreEntry? {
        // Only the head-referenced commit digest is wanted here, to exclude it
        // from the staged candidates — no authority is being claimed or needed.
        // Reading `headCAS.currentHead` directly would not be equivalent: when
        // the head sits at a later epoch, the chain walk is what locates the
        // ancestor commit at the requested epoch, and it enforces the
        // structural bindings along the way.
        let headDigest = try await unvalidatedHeadPolicy(
            for: scopeID,
            epoch: epoch
        )?.commit.recordDigest
        let candidates = try await transitionCommits(in: scopeID, epoch: epoch)
            .filter { $0.recordDigest != headDigest }
        guard candidates.count <= 1 else {
            throw SecretSyncCloudKitPolicyStoreError.competingStagedPolicies
        }
        guard let candidate = candidates.first else { return nil }
        return try await reconstructPolicy(
            commitDigest: candidate.recordDigest,
            state: .staged
        )
    }

    /// Reconstruct one exact staged entry from a transition-commit digest.
    public func reconstructPolicy(
        commitDigest: SecretRecordDigest
    ) async throws -> SecretPolicyStoreEntry {
        try await reconstructPolicy(commitDigest: commitDigest, state: .staged)
    }

    private func transitionCommits(
        in scopeID: SecretScopeID,
        epoch: UInt64
    ) async throws -> [SecretTransitionCommit] {
        let changes: CloudKitZoneChanges
        do {
            changes = try await database.fetchZoneChanges(
                inZoneWith: SecretSyncCloudKitZones.controlZoneID,
                since: nil
            )
        } catch {
            throw SecretSyncCloudKitPolicyStoreError.transportFailure
        }
        var commits: [SecretTransitionCommit] = []
        for record in changes.modifiedRecords
            where record.recordType == SecretSyncCloudKitRecordType.transitionCommit.rawValue
        {
            let immutable = try decode(record, as: .transitionCommit)
            let commit = try parseTransitionCommit(immutable)
            if commit.scopeID == scopeID, commit.policyEpoch == epoch {
                commits.append(commit)
            }
        }
        let unique = Set(commits.map(\.recordDigest))
        guard unique.count == commits.count else {
            throw SecretSyncCloudKitPolicyStoreError.competingStagedPolicies
        }
        return commits
    }
}
