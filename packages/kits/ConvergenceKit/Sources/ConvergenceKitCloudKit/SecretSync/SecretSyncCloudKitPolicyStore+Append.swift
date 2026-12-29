// Immutable graph writes for SecretSyncCloudKitPolicyStore.

import CloudKit
import ConvergenceKit
import Foundation

extension SecretSyncCloudKitPolicyStore {
    public func appendStagedPolicy(
        _ entry: SecretPolicyStoreEntry
    ) async throws {
        // Keep the full immutable graph enumeration together: this list is the
        // auditable WRITE-SURFACE, and splitting it across helpers risks adding
        // a model record without adding its corresponding CloudKit write.
        guard entry.records.state == .staged else {
            throw SecretSyncCloudKitPolicyStoreError.referenceMismatch
        }
        var values: [(SecretSyncCloudKitRecordType, SecretRecordDigest, Data)] = []
        func append<T: SecretSyncCanonicalEncodable>(
            _ type: SecretSyncCloudKitRecordType,
            _ digest: SecretRecordDigest,
            _ value: T
        ) throws {
            values.append((type, digest, try value.canonicalBytes()))
        }

        try append(
            .signedPolicyEpoch,
            entry.records.signedPolicy.recordDigest,
            entry.records.signedPolicy
        )
        try append(
            .scopeSnapshot,
            entry.records.signedPolicy.policy.scopeSnapshot.snapshotDigest,
            entry.records.signedPolicy.policy.scopeSnapshot
        )
        try append(
            .sealedPayload,
            entry.records.sealedPayload.recordDigest,
            entry.records.sealedPayload
        )
        for value in entry.records.recipientEnvelopes {
            try append(.recipientEnvelope, value.recordDigest, value)
        }
        if let value = entry.records.recoveryEnvelope {
            try append(.recoveryEnvelope, value.recordDigest, value)
        }
        if let value = entry.records.recoveryAuthorization {
            try append(
                .fullLossRecoveryAuthorization,
                value.recordDigest,
                value
            )
        }
        for value in entry.records.purgeRequirements {
            try append(.purgeRequirement, value.recordDigest, value)
        }
        for value in entry.records.purgeReceipts {
            try append(.purgeReceipt, value.recordDigest, value)
        }
        for value in entry.trustRecords {
            try append(.deviceTrustRecord, value.recordDigest, value)
        }
        for value in entry.credentials {
            let proofBytes = try value.enrollmentProof.canonicalBytes()
            let proofDigest = try digester.digest(canonicalBytes: proofBytes)
            values.append((.deviceEnrollmentProof, proofDigest, proofBytes))
            try append(
                .deviceCredential,
                digester.digest(canonicalBytes: value.canonicalBytes()),
                value
            )
        }
        // The commit is staged last so a partially written graph cannot leave
        // a discoverable commit that references absent authority records.
        try append(.transitionCommit, entry.commit.recordDigest, entry.commit)

        for (type, digest, canonicalBytes) in values {
            let value: SecretSyncCloudKitImmutableRecord
            do {
                value = try SecretSyncCloudKitImmutableRecord(
                    type: type,
                    digest: digest,
                    canonicalBytes: canonicalBytes,
                    digester: digester
                )
            } catch {
                throw SecretSyncCloudKitPolicyStoreError.invalidCanonicalRecord
            }
            let record = try CKRecordMapping.secretSyncRecord(value)
            try await saveImmutable(record)
        }
    }

    private func saveImmutable(_ record: CKRecord) async throws {
        let result: (
            saveResults: [CKRecord.ID: Result<CKRecord, any Error>],
            deleteResults: [CKRecord.ID: Result<Void, any Error>]
        )
        do {
            result = try await database.modifySecretSyncRecords(
                saving: [record],
                digester: digester
            )
        } catch {
            throw SecretSyncCloudKitPolicyStoreError.immutableWriteFailed
        }
        guard let item = result.saveResults[record.recordID] else {
            throw SecretSyncCloudKitPolicyStoreError.immutableWriteFailed
        }
        switch item {
        case .success:
            return
        case .failure(let error):
            guard let cloudError = error as? CKError,
                  cloudError.code == .serverRecordChanged else {
                throw SecretSyncCloudKitPolicyStoreError.immutableWriteFailed
            }
            let existing = try await fetchExact([record.recordID])
            guard let value = existing[record.recordID] else {
                throw SecretSyncCloudKitPolicyStoreError.incompleteRecordSet
            }
            do {
                try CKRecordMapping.validateSecretSyncImmutableIdempotency(
                    existing: value,
                    retry: record,
                    digester: digester
                )
            } catch {
                throw SecretSyncCloudKitPolicyStoreError.immutableWriteFailed
            }
        }
    }
}
