// U5ScriptedDatabase: scripted in-memory CloudKit database for the SecretSync tests. Over 150 lines: one actor whose stored state and record paths stay together.
@testable import ConvergenceKitCloudKitTestSupport
import CloudKit
@testable import ConvergenceKit
import Foundation
import Testing
@testable import ConvergenceKitCloudKit

actor U5ScriptedDatabase: CloudKitDatabaseProtocol {
    struct ModifyCapture: Sendable {
        let types: [String]
        let savePolicy: CKModifyRecordsOperation.RecordSavePolicy
        let atomically: Bool
    }

    var records: [CKRecord.ID: CKRecord] = [:]
    private var captures: [ModifyCapture] = []
    var zoneSaveBatches: [[CKRecordZone.ID]] = []
    private var detachedHeadCandidate = false
    private var preservedHeadChangeTag = false
    private var failNextHeadCAS = false
    private var failNextFetchTransport = false
    private var injectUnexpectedFetchResult = false
    private var suspendedHeadFetchID: CKRecord.ID?
    private var headFetchIsSuspended = false
    private var headFetchContinuation: CheckedContinuation<Void, Never>?
    private var headFetchWaiters: [CheckedContinuation<Void, Never>] = []
    private var suspendNextHeadCAS = false
    private var headCASIsSuspended = false
    private var headCASContinuation: CheckedContinuation<Void, Never>?
    private var headCASWaiters: [CheckedContinuation<Void, Never>] = []
    private var failNextHeadCASTransportBeforeSave = false
    private var failNextHeadCASAmbiguouslyAfterSave = false

    var savedHeadCount: Int {
        records.values.filter {
            $0.recordType == SecretSyncCloudKitRecordType.scopeHead.rawValue
        }.count
    }

    var headCASAttemptCount: Int {
        captures.filter { $0.types == [SecretSyncCloudKitRecordType.scopeHead.rawValue] }.count
    }

    var savedZoneBatches: [[CKRecordZone.ID]] { zoneSaveBatches }
    var observedDetachedHeadCandidate: Bool { detachedHeadCandidate }
    var observedPreservedHeadChangeTag: Bool { preservedHeadChangeTag }

    func setFailNextHeadCAS(_ value: Bool) { failNextHeadCAS = value }
    func setFailNextFetchTransport(_ value: Bool) {
        failNextFetchTransport = value
    }
    func setInjectUnexpectedFetchResult(_ value: Bool) {
        injectUnexpectedFetchResult = value
    }

    func suspendNextHeadFetch(scopeID: SecretScopeID) {
        suspendedHeadFetchID = Self.headID(scopeID)
    }

    func waitForHeadFetchSuspension() async {
        if headFetchIsSuspended { return }
        await withCheckedContinuation { continuation in
            headFetchWaiters.append(continuation)
        }
    }

    func resumeHeadFetch() {
        headFetchContinuation?.resume()
        headFetchContinuation = nil
        headFetchIsSuspended = false
    }

    func setSuspendNextHeadCAS(_ value: Bool) {
        suspendNextHeadCAS = value
    }

    func waitForHeadCASSuspension() async {
        if headCASIsSuspended { return }
        await withCheckedContinuation { continuation in
            headCASWaiters.append(continuation)
        }
    }

    func resumeHeadCAS() {
        headCASContinuation?.resume()
        headCASContinuation = nil
        headCASIsSuspended = false
    }

    func setFailNextHeadCASTransportBeforeSave(_ value: Bool) {
        failNextHeadCASTransportBeforeSave = value
    }

    func setFailNextHeadCASAmbiguouslyAfterSave(_ value: Bool) {
        failNextHeadCASAmbiguouslyAfterSave = value
    }

    func removeHead(scopeID: SecretScopeID) {
        records.removeValue(forKey: Self.headID(scopeID))
    }

    func replaceHead(_ value: SecretSyncCloudKitScopeHead) throws {
        let record = try CKRecordMapping.secretSyncScopeHeadRecord(value)
        records[record.recordID] = record
    }

    func removeRecord(
        digest: SecretRecordDigest,
        type: SecretSyncCloudKitRecordType
    ) {
        records.removeValue(forKey: Self.recordID(digest, type: type))
    }

    func tamperCanonicalBytes(
        digest: SecretRecordDigest,
        type: SecretSyncCloudKitRecordType
    ) {
        let id = Self.recordID(digest, type: type)
        records[id]?["ss_canonical_bytes"] = Data([0x00]) as NSData
    }

    func modifyRecords(
        saving recordsToSave: [CKRecord],
        deleting recordIDsToDelete: [CKRecord.ID],
        savePolicy: CKModifyRecordsOperation.RecordSavePolicy,
        atomically: Bool
    ) async throws -> (
        saveResults: [CKRecord.ID: Result<CKRecord, any Error>],
        deleteResults: [CKRecord.ID: Result<Void, any Error>]
    ) {
        captures.append(
            ModifyCapture(
                types: recordsToSave.map(\.recordType),
                savePolicy: savePolicy,
                atomically: atomically
            )
        )
        var saveResults: [CKRecord.ID: Result<CKRecord, any Error>] = [:]
        for record in recordsToSave {
            if record.recordType
                == SecretSyncCloudKitRecordType.scopeHead.rawValue,
                let existing = records[record.recordID]
            {
                detachedHeadCandidate = detachedHeadCandidate
                    || record !== existing
                preservedHeadChangeTag = preservedHeadChangeTag
                    || record.recordChangeTag == existing.recordChangeTag
            }
            if record.recordType
                == SecretSyncCloudKitRecordType.scopeHead.rawValue,
                suspendNextHeadCAS
            {
                suspendNextHeadCAS = false
                headCASIsSuspended = true
                let waiters = headCASWaiters
                headCASWaiters.removeAll()
                waiters.forEach { $0.resume() }
                await withCheckedContinuation { continuation in
                    headCASContinuation = continuation
                }
            }
            if record.recordType
                == SecretSyncCloudKitRecordType.scopeHead.rawValue,
                failNextHeadCASTransportBeforeSave
            {
                failNextHeadCASTransportBeforeSave = false
                throw CKError(.networkFailure)
            }
            if record.recordType
                == SecretSyncCloudKitRecordType.scopeHead.rawValue,
                failNextHeadCASAmbiguouslyAfterSave
            {
                failNextHeadCASAmbiguouslyAfterSave = false
                records[record.recordID] = record
                throw CKError(.networkFailure)
            }
            if record.recordType == SecretSyncCloudKitRecordType.scopeHead.rawValue,
               failNextHeadCAS
            {
                failNextHeadCAS = false
                saveResults[record.recordID] = .failure(CKError(.serverRecordChanged))
            } else if record.recordType
                == SecretSyncCloudKitRecordType.scopeHead.rawValue,
                let existing = records[record.recordID],
                let existingHead = try? CKRecordMapping
                    .decodeSecretSyncScopeHead(existing),
                let candidateHead = try? CKRecordMapping
                    .decodeSecretSyncScopeHead(record),
                existingHead.policyEpoch >= candidateHead.policyEpoch
            {
                // The in-memory CKRecord test double has no writable server
                // change tag, so epoch monotonicity models the server's stale
                // conditional-write rejection for deterministic CAS races.
                saveResults[record.recordID] = .failure(
                    CKError(.serverRecordChanged)
                )
            } else if let existing = records[record.recordID],
                      record.recordType != SecretSyncCloudKitRecordType.scopeHead.rawValue
            {
                saveResults[record.recordID] = .failure(
                    CKError(
                        .serverRecordChanged,
                        userInfo: [CKRecordChangedErrorServerRecordKey: existing]
                    )
                )
            } else {
                records[record.recordID] = record
                saveResults[record.recordID] = .success(record)
            }
        }
        return (
            saveResults,
            Dictionary(uniqueKeysWithValues: recordIDsToDelete.map { ($0, .success(())) })
        )
    }

    func fetch(
        withRecordIDs recordIDs: [CKRecord.ID]
    ) async throws -> [CKRecord.ID: Result<CKRecord, any Error>] {
        if let suspendedHeadFetchID,
           recordIDs == [suspendedHeadFetchID]
        {
            self.suspendedHeadFetchID = nil
            headFetchIsSuspended = true
            let waiters = headFetchWaiters
            headFetchWaiters.removeAll()
            waiters.forEach { $0.resume() }
            await withCheckedContinuation { continuation in
                headFetchContinuation = continuation
            }
        }
        if failNextFetchTransport {
            failNextFetchTransport = false
            throw CKError(.networkFailure)
        }
        var result: [CKRecord.ID: Result<CKRecord, any Error>] = [:]
        for id in recordIDs {
            if let record = records[id] {
                result[id] = .success(record)
            } else {
                result[id] = .failure(CKError(.unknownItem))
            }
        }
        if injectUnexpectedFetchResult {
            let extra = CKRecord.ID(
                recordName: "unexpected",
                zoneID: SecretSyncCloudKitZones.controlZoneID
            )
            result[extra] = .failure(CKError(.unknownItem))
        }
        return result
    }

    private static func recordID(
        _ digest: SecretRecordDigest,
        type: SecretSyncCloudKitRecordType
    ) -> CKRecord.ID {
        CKRecord.ID(
            recordName: digest.bytes.map { String(format: "%02x", $0) }.joined(),
            zoneID: SecretSyncCloudKitZones.zoneID(for: type)
        )
    }

    private static func headID(_ scopeID: SecretScopeID) -> CKRecord.ID {
        var value = scopeID.rawValue.uuid
        let bytes = withUnsafeBytes(of: &value) { Data($0) }
        return CKRecord.ID(
            recordName: bytes.map { String(format: "%02x", $0) }.joined(),
            zoneID: SecretSyncCloudKitZones.controlZoneID
        )
    }
}
