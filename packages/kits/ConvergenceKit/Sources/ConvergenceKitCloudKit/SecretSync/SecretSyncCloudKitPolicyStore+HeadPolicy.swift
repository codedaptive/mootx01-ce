// Head reads for SecretSyncCloudKitPolicyStore: the head-referenced
// graph at an epoch, and the current mutable head.

import CloudKit
import ConvergenceKit
import Foundation

extension SecretSyncCloudKitPolicyStore {
    /// Reconstructs the graph the mutable scope head references at `epoch`,
    /// making no claim about its authority.
    ///
    /// What the walk below proves: every fetched record is content-addressed by
    /// its own canonical bytes, the commit chain descends epoch by epoch to the
    /// requested epoch, genesis carries no predecessor or purge evidence, and
    /// each epoch's purge requirements correspond exactly to the recipients its
    /// predecessor dropped.
    ///
    /// What it does not prove: authority. Signature fields are round-tripped as
    /// opaque bytes and no verifier runs, because this actor holds only a
    /// database and a digester — it has no trusted credentials, no external
    /// freshness commitment and no signature verifier, and acquiring them would
    /// move credential material into a transport actor.
    ///
    /// The scope head is mutable. A party who can write SecretSync records can
    /// stage a structurally valid graph carrying arbitrary signature bytes and
    /// point the head at it, and every check here will pass. Entries are
    /// therefore returned as `.staged`; the caller validates through
    /// `SecretPolicyValidator` before trusting them. `compareAndAdvance`
    /// remains the only path that acts on validated authority.
    ///
    /// The returned entry's `credentials` and `trustRecords` come out of the
    /// same untrusted graph and must never be fed back as the validator's
    /// trusted set — that would check a forgery against credentials the forger
    /// supplied. The trusted set belongs to the caller's own custody.
    public func unvalidatedHeadPolicy(
        for scopeID: SecretScopeID,
        epoch: UInt64
    ) async throws -> SecretPolicyStoreEntry? {
        guard var head = try await headCAS.currentHead(for: scopeID),
              head.policyEpoch >= epoch else {
            return nil
        }
        while true {
            let entry = try await reconstructPolicy(
                commitDigest: head.commitDigest,
                state: .staged
            )
            guard entry.commit.scopeID == head.scopeID,
                  entry.commit.policyEpoch == head.policyEpoch,
                  entry.commit.recordDigest == head.commitDigest,
                  entry.commit.policyDigest == head.policyDigest else {
                throw SecretSyncCloudKitPolicyStoreError.referenceMismatch
            }
            if head.policyEpoch == 1 {
                guard epoch == 1,
                      entry.commit.predecessorCommitDigest == nil,
                      entry.records.signedPolicy.policy
                        .predecessorPolicyDigest == nil,
                      entry.records.purgeRequirements.isEmpty,
                      entry.records.purgeReceipts.isEmpty else {
                    throw SecretSyncCloudKitPolicyStoreError.referenceMismatch
                }
                return entry
            }
            guard let predecessor = entry.commit.predecessorCommitDigest else {
                throw SecretSyncCloudKitPolicyStoreError.referenceMismatch
            }
            let predecessorEntry = try await reconstructPolicy(
                commitDigest: predecessor,
                state: .staged
            )
            let priorRecipients = Set(
                predecessorEntry.records.signedPolicy.policy
                    .authorizedRecipientCredentialIDs
            )
            let currentRecipients = Set(
                entry.records.signedPolicy.policy
                    .authorizedRecipientCredentialIDs
            )
            let removedRecipients = priorRecipients
                .subtracting(currentRecipients)
            let purgeTargets = Set(
                entry.records.purgeRequirements.map(\.targetCredentialID)
            )
            guard predecessorEntry.commit.scopeID == head.scopeID,
                  predecessorEntry.commit.recordDigest == predecessor,
                  predecessorEntry.commit.policyEpoch
                    == head.policyEpoch - 1,
                  entry.records.signedPolicy.policy.predecessorPolicyDigest
                    == predecessorEntry.commit.policyDigest,
                  entry.commit.generationID
                    != predecessorEntry.commit.generationID,
                  purgeTargets == removedRecipients,
                  entry.records.purgeRequirements.count
                    == removedRecipients.count,
                  entry.records.purgeRequirements.allSatisfy({ requirement in
                      requirement.supersededGenerationID
                        == predecessorEntry.commit.generationID
                  })
            else {
                throw SecretSyncCloudKitPolicyStoreError.referenceMismatch
            }
            if head.policyEpoch == epoch { return entry }
            head = try SecretPolicyStoreHead(
                scopeID: predecessorEntry.commit.scopeID,
                policyEpoch: predecessorEntry.commit.policyEpoch,
                commitDigest: predecessorEntry.commit.recordDigest,
                policyDigest: predecessorEntry.commit.policyDigest
            )
        }
    }

    public func policyHead(
        for scopeID: SecretScopeID
    ) async throws -> SecretPolicyStoreHead? {
        try await headCAS.currentHead(for: scopeID)
    }
}
