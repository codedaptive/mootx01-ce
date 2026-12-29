// Exact policy-graph reconstruction for SecretSyncCloudKitPolicyStore.
// This file is over 150 lines because it holds one method of about 152 lines,
// kept whole so each fetch follows the record it depends on and the
// authority boundary stays auditable in one place (see its comment).

import CloudKit
import ConvergenceKit
import Foundation

extension SecretSyncCloudKitPolicyStore {
    // Reconstruction deliberately remains one sequential method: every fetch
    // depends on a digest parsed from the preceding record, and preserving that
    // order makes the authority boundary auditable and prevents partial graphs
    // from being accidentally promoted by independent helper tasks.
    func reconstructPolicy(
        commitDigest: SecretRecordDigest,
        state: SecretTransitionState
    ) async throws -> SecretPolicyStoreEntry {
        let commitRecord = try await fetchImmutable(
            digest: commitDigest,
            type: .transitionCommit
        )
        let commit = try parseTransitionCommit(commitRecord)

        let policyRecord = try await fetchImmutable(
            digest: commit.policyDigest,
            type: .signedPolicyEpoch
        )
        let signedPolicy = try parseSignedPolicy(policyRecord)
        guard signedPolicy.recordDigest == commit.policyDigest else {
            throw SecretSyncCloudKitPolicyStoreError.referenceMismatch
        }

        let scopeRecord = try await fetchImmutable(
            digest: commit.scopeSnapshotDigest,
            type: .scopeSnapshot
        )
        let scope = try parseScopeSnapshot(scopeRecord)
        guard scope == signedPolicy.policy.scopeSnapshot,
              try scope.canonicalBytes()
                == signedPolicy.policy.scopeSnapshot.canonicalBytes() else {
            throw SecretSyncCloudKitPolicyStoreError.referenceMismatch
        }

        let payload = try parseSealedPayload(
            await fetchImmutable(
                digest: commit.sealedPayloadDigest,
                type: .sealedPayload
            )
        )
        var recipients: [RecipientKeyEnvelope] = []
        recipients.reserveCapacity(commit.recipientEnvelopeDigests.count)
        for digest in commit.recipientEnvelopeDigests {
            let record = try await fetchImmutable(
                digest: digest,
                type: .recipientEnvelope
            )
            recipients.append(try parseRecipientEnvelope(record))
        }
        let recovery: RecoveryEnvelope?
        if let digest = commit.recoveryEnvelopeDigest {
            let record = try await fetchImmutable(
                digest: digest,
                type: .recoveryEnvelope
            )
            recovery = try parseRecoveryEnvelope(record)
        } else {
            recovery = nil
        }
        var purgeRequirements: [PurgeRequirement] = []
        purgeRequirements.reserveCapacity(commit.purgeRequirementDigests.count)
        for digest in commit.purgeRequirementDigests {
            let record = try await fetchImmutable(
                digest: digest,
                type: .purgeRequirement
            )
            purgeRequirements.append(try parsePurgeRequirement(record))
        }
        var purgeReceipts: [SignedPurgeReceipt] = []
        purgeReceipts.reserveCapacity(commit.purgeReceiptDigests.count)
        for digest in commit.purgeReceiptDigests {
            let record = try await fetchImmutable(
                digest: digest,
                type: .purgeReceipt
            )
            purgeReceipts.append(try parsePurgeReceipt(record))
        }
        let recoveryAuthorization: FullLossRecoveryAuthorization?
        if let digest = commit.recoveryAuthorizationDigest {
            let record = try await fetchImmutable(
                digest: digest,
                type: .fullLossRecoveryAuthorization
            )
            recoveryAuthorization = try FullLossRecoveryAuthorization(
                recordDigest: digest,
                canonicalBytes: record.canonicalBytes
            )
        } else {
            recoveryAuthorization = nil
        }
        var trustRecords: [DeviceTrustRecord] = []
        trustRecords.reserveCapacity(
            signedPolicy.policy.trustedDeviceRecordDigests.count
        )
        for digest in signedPolicy.policy.trustedDeviceRecordDigests {
            let record = try await fetchImmutable(
                digest: digest,
                type: .deviceTrustRecord
            )
            trustRecords.append(try parseTrustRecord(record))
        }
        var credentials: [TrustedDeviceCredential] = []
        credentials.reserveCapacity(trustRecords.count)
        for trustRecord in trustRecords {
            let credentialRecord = try await fetchImmutable(
                digest: trustRecord.credentialDigest,
                type: .deviceCredential
            )
            let credential = try parseCredential(credentialRecord)
            let proofBytes = try credential.enrollmentProof.canonicalBytes()
            let proofDigest = try digester.digest(canonicalBytes: proofBytes)
            let proofRecord = try await fetchImmutable(
                digest: proofDigest,
                type: .deviceEnrollmentProof
            )
            guard proofRecord.canonicalBytes == proofBytes else {
                throw SecretSyncCloudKitPolicyStoreError.referenceMismatch
            }
            credentials.append(credential)
        }

        try validateStructuralBindings(
            commit: commit,
            signedPolicy: signedPolicy,
            payload: payload,
            recipients: recipients,
            recovery: recovery,
            purgeRequirements: purgeRequirements,
            purgeReceipts: purgeReceipts,
            recoveryAuthorization: recoveryAuthorization,
            credentials: credentials,
            trustRecords: trustRecords
        )

        do {
            let records = try SecretControlRecords(
                state: state,
                signedPolicy: signedPolicy,
                sealedPayload: payload,
                recipientEnvelopes: recipients,
                recoveryEnvelope: recovery,
                purgeRequirements: purgeRequirements,
                purgeReceipts: purgeReceipts,
                recoveryAuthorization: recoveryAuthorization
            )
            return try SecretPolicyStoreEntry(
                commit: commit,
                records: records,
                credentials: credentials,
                trustRecords: trustRecords,
                digester: digester
            )
        } catch {
            throw SecretSyncCloudKitPolicyStoreError.referenceMismatch
        }
    }
}
