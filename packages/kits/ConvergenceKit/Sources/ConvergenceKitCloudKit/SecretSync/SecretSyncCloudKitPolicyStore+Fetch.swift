// Exact CloudKit fetches and immutable-record decoding for
// SecretSyncCloudKitPolicyStore.

import CloudKit
import ConvergenceKit
import Foundation

extension SecretSyncCloudKitPolicyStore {
    func fetchImmutable(
        digest: SecretRecordDigest,
        type: SecretSyncCloudKitRecordType
    ) async throws -> SecretSyncCloudKitImmutableRecord {
        let id = Self.recordID(digest: digest, type: type)
        let fetched = try await fetchExact([id])
        guard let record = fetched[id] else {
            throw SecretSyncCloudKitPolicyStoreError.incompleteRecordSet
        }
        return try decode(record, as: type)
    }

    func fetchExact(
        _ ids: [CKRecord.ID]
    ) async throws -> [CKRecord.ID: CKRecord] {
        guard Set(ids).count == ids.count else {
            throw SecretSyncCloudKitPolicyStoreError.incompleteFetchResults
        }
        let results: [CKRecord.ID: Result<CKRecord, any Error>]
        do {
            results = try await database.fetch(withRecordIDs: ids)
        } catch {
            throw SecretSyncCloudKitPolicyStoreError.transportFailure
        }
        guard Set(results.keys) == Set(ids) else {
            throw SecretSyncCloudKitPolicyStoreError.incompleteFetchResults
        }
        var records: [CKRecord.ID: CKRecord] = [:]
        for id in ids {
            guard let result = results[id] else {
                throw SecretSyncCloudKitPolicyStoreError.incompleteFetchResults
            }
            switch result {
            case .success(let record):
                records[id] = record
            case .failure:
                throw SecretSyncCloudKitPolicyStoreError.incompleteRecordSet
            }
        }
        return records
    }

    func decode(
        _ record: CKRecord,
        as expected: SecretSyncCloudKitRecordType
    ) throws -> SecretSyncCloudKitImmutableRecord {
        do {
            let value = try CKRecordMapping.decodeSecretSyncImmutableRecord(
                record,
                digester: digester
            )
            guard value.type == expected else {
                throw SecretSyncCloudKitPolicyStoreError.invalidCanonicalRecord
            }
            return value
        } catch let error as SecretSyncCloudKitPolicyStoreError {
            throw error
        } catch {
            throw SecretSyncCloudKitPolicyStoreError.invalidCanonicalRecord
        }
    }

    private static func recordID(
        digest: SecretRecordDigest,
        type: SecretSyncCloudKitRecordType
    ) -> CKRecord.ID {
        CKRecord.ID(
            recordName: digest.bytes.secretSyncLowercaseHex,
            zoneID: SecretSyncCloudKitZones.zoneID(for: type)
        )
    }
}
