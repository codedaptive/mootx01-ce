import Foundation
@testable import ConvergenceKit

extension TransitionFixture {
    func commitWith(
        epoch: UInt64,
        digestByte: UInt8,
        predecessorDigest: SecretRecordDigest? = nil,
        scopeID: SecretScopeID? = nil,
        generationID: SecretGenerationID? = nil
    ) throws -> SecretTransitionCommit {
        try SecretTransitionCommit(
            recordDigest: digest(digestByte),
            scopeID: scopeID ?? commit.scopeID,
            policyEpoch: epoch,
            predecessorCommitDigest: predecessorDigest
                ?? commit.predecessorCommitDigest,
            policyDigest: commit.policyDigest,
            scopeSnapshotDigest: commit.scopeSnapshotDigest,
            generationID: generationID ?? commit.generationID,
            sealedPayloadDigest: commit.sealedPayloadDigest,
            recipientEnvelopeDigests: commit.recipientEnvelopeDigests,
            recoveryEnvelopeDigest: commit.recoveryEnvelopeDigest,
            purgeRequirementDigests: commit.purgeRequirementDigests,
            purgeReceiptDigests: commit.purgeReceiptDigests,
            recoveryAuthorizationDigest: commit.recoveryAuthorizationDigest,
            signerCredentialID: commit.signerCredentialID,
            signature: commit.signature
        )
    }

    func commitReplacingPurge(
        requirementDigests: [SecretRecordDigest],
        receiptDigests: [SecretRecordDigest]
    ) throws -> SecretTransitionCommit {
        try SecretTransitionCommit(
            recordDigest: commit.recordDigest,
            scopeID: commit.scopeID,
            policyEpoch: commit.policyEpoch,
            predecessorCommitDigest: commit.predecessorCommitDigest,
            policyDigest: commit.policyDigest,
            scopeSnapshotDigest: commit.scopeSnapshotDigest,
            generationID: commit.generationID,
            sealedPayloadDigest: commit.sealedPayloadDigest,
            recipientEnvelopeDigests: commit.recipientEnvelopeDigests,
            recoveryEnvelopeDigest: commit.recoveryEnvelopeDigest,
            purgeRequirementDigests: requirementDigests,
            purgeReceiptDigests: receiptDigests,
            recoveryAuthorizationDigest: commit.recoveryAuthorizationDigest,
            signerCredentialID: commit.signerCredentialID,
            signature: commit.signature
        )
    }

    func validate(
        records: SecretControlRecords? = nil,
        commit candidateCommit: SecretTransitionCommit? = nil,
        trustedCredentials candidateCredentials: [TrustedDeviceCredential]? = nil,
        trustedDeviceRecords candidateTrustRecords: [DeviceTrustRecord]? = nil,
        usingDigester suppliedDigester: TestDigesting? = nil
    ) throws -> SecretControlSnapshot {
        let records = records ?? self.records
        let commit = candidateCommit ?? self.commit
        let trustRecords = candidateTrustRecords ?? self.trustRecords
        return try SecretPolicyValidator.validateTransition(
            currentSnapshot: currentSnapshot,
            stagedRecords: records,
            commit: commit,
            trustedCredentials: candidateCredentials ?? trustedCredentials,
            trustedDeviceRecords: trustRecords,
            knownCompetingChildDigests: [],
            externalFreshness: externalFreshness,
            digester: suppliedDigester
                ?? digester(
                    for: records,
                    commit: commit,
                    trustRecords: trustRecords
                ),
            signatureVerifier: TestSignatureVerifier(
                acceptedSignatures: acceptedSignatures
            )
        )
    }

    private func digester(
        for records: SecretControlRecords,
        commit: SecretTransitionCommit,
        trustRecords: [DeviceTrustRecord]
    ) -> TestDigesting {
        var mappings: [Data: SecretRecordDigest] = [:]
        func add<T: SecretSyncCanonicalEncodable>(
            _ value: T,
            digest: SecretRecordDigest
        ) {
            if let bytes = try? value.canonicalBytes() {
                mappings[bytes] = digest
            }
        }
        add(
            records.signedPolicy.policy.scopeSnapshot,
            digest: records.signedPolicy.policy.scopeSnapshot.snapshotDigest
        )
        for credential in trustedCredentials {
            if let record = trustRecords.first(where: {
                $0.credentialID == credential.credentialID
            }) ?? self.trustRecords.first(where: {
                $0.credentialID == credential.credentialID
            }) {
                add(credential, digest: record.credentialDigest)
            }
        }
        for record in trustRecords {
            add(record, digest: record.recordDigest)
        }
        for record in self.trustRecords {
            add(record, digest: record.recordDigest)
        }
        add(records.signedPolicy, digest: records.signedPolicy.recordDigest)
        add(records.sealedPayload, digest: records.sealedPayload.recordDigest)
        for envelope in records.recipientEnvelopes {
            add(envelope, digest: envelope.recordDigest)
        }
        if let recovery = records.recoveryEnvelope {
            add(recovery, digest: recovery.recordDigest)
        }
        for requirement in records.purgeRequirements {
            add(requirement, digest: requirement.recordDigest)
        }
        for receipt in records.purgeReceipts {
            add(receipt, digest: receipt.recordDigest)
        }
        add(commit, digest: commit.recordDigest)
        return TestDigesting(mappings: mappings)
    }
}
