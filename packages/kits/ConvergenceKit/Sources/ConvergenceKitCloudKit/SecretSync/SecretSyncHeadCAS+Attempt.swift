// SecretSyncHeadCAS.attempt: fetch, conditional write and outcome classification for one head advance.

import CloudKit
import ConvergenceKit
import Foundation

extension SecretSyncHeadCAS {
    func attempt(
        _ precondition: SecretPolicyAdvancePrecondition
    ) async throws -> SecretSyncHeadCASAttempt {
        // Fetch, detach, conditionally write, and classify the server outcome
        // remain one bounded state machine so no helper can accidentally reuse
        // a stale fetched record or bypass the sole-writer conditional seam.
        let currentRecord = try await fetchCurrentRecord(
            for: precondition.candidateHead.scopeID
        )
        let recordToSave: CKRecord

        if let expected = precondition.expectedHead {
            guard let currentRecord else {
                throw SecretSyncHeadCASError.rollbackDetected
            }
            let current = try Self.storeHead(from: currentRecord)
            guard current == expected else {
                return .stale(current)
            }
            // CKRecord is reference-backed. Mutating the fetched instance can
            // alias a database cache or test transport before CloudKit accepts
            // the conditional write. A secure-coding round trip preserves its
            // system fields/change tag while isolating the candidate mutation.
            let candidateRecord = try Self.detachedCopy(of: currentRecord)
            recordToSave = try CKRecordMapping.applyingSecretSyncScopeHead(
                Self.cloudHead(from: precondition.candidateHead),
                to: candidateRecord
            )
        } else {
            if let currentRecord {
                return .stale(try Self.storeHead(from: currentRecord))
            }
            recordToSave = try CKRecordMapping.secretSyncScopeHeadRecord(
                Self.cloudHead(from: precondition.candidateHead)
            )
        }

        // This is the recovery publication linearization boundary. It runs
        // after the awaited fetch and record construction. The owned clock
        // sample, validity check, cancellation check, and one-shot consumption
        // are synchronous actor-isolated operations immediately before the
        // single database invocation below.
        try admitRecoveryPublicationIfNeeded(precondition)

        let result: (
            saveResults: [CKRecord.ID: Result<CKRecord, any Error>],
            deleteResults: [CKRecord.ID: Result<Void, any Error>]
        )
        do {
            result = try await database.modifySecretSyncRecords(
                saving: [recordToSave],
                digester: digester
            )
        } catch {
            // A thrown transport result is ambiguous: CloudKit may have
            // accepted the conditional write. Recovery never reissues the
            // consumed capability; only the exact candidate head can classify
            // this one issued attempt as successful.
            if precondition.recoveryPublicationCapability != nil,
               let authoritative = try? await currentHead(
                   for: precondition.candidateHead.scopeID
               ),
               authoritative == precondition.candidateHead
            {
                return .advanced(authoritative)
            }
            throw SecretSyncHeadCASError.transportFailure
        }
        guard let item = result.saveResults[recordToSave.recordID] else {
            throw SecretSyncHeadCASError.conditionalWriteFailed
        }
        switch item {
        case .success:
            return .advanced(precondition.candidateHead)
        case .failure(let error):
            if let cloudError = error as? CKError,
               cloudError.code == .serverRecordChanged
            {
                return .stale(
                    try await currentHead(for: precondition.candidateHead.scopeID)
                )
            }
            throw SecretSyncHeadCASError.conditionalWriteFailed
        }
    }

    private func fetchCurrentRecord(
        for scopeID: SecretScopeID
    ) async throws -> CKRecord? {
        let id = Self.recordID(for: scopeID)
        let results: [CKRecord.ID: Result<CKRecord, any Error>]
        do {
            results = try await database.fetch(withRecordIDs: [id])
        } catch {
            throw SecretSyncHeadCASError.transportFailure
        }
        guard Set(results.keys) == [id], let result = results[id] else {
            throw SecretSyncHeadCASError.incompleteFetchResults
        }
        switch result {
        case .success(let record):
            _ = try Self.storeHead(from: record)
            return record
        case .failure(let error):
            if let cloudError = error as? CKError, cloudError.code == .unknownItem {
                return nil
            }
            throw SecretSyncHeadCASError.transportFailure
        }
    }

    private static func detachedCopy(of record: CKRecord) throws -> CKRecord {
        do {
            let data = try NSKeyedArchiver.archivedData(
                withRootObject: record,
                requiringSecureCoding: true
            )
            guard let copy = try NSKeyedUnarchiver.unarchivedObject(
                ofClass: CKRecord.self,
                from: data
            ) else {
                throw SecretSyncHeadCASError.invalidHead
            }
            return copy
        } catch let error as SecretSyncHeadCASError {
            throw error
        } catch {
            throw SecretSyncHeadCASError.invalidHead
        }
    }

    private static func cloudHead(
        from head: SecretPolicyStoreHead
    ) throws -> SecretSyncCloudKitScopeHead {
        try SecretSyncCloudKitScopeHead(
            scopeID: head.scopeID,
            policyEpoch: head.policyEpoch,
            headCommitDigest: head.commitDigest,
            policyDigest: head.policyDigest
        )
    }
}
