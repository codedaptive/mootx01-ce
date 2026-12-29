// MultiPageFake.swift
//
// Two-page CloudKitDatabaseProtocol fake for the zone snapshot pagination and manifest-scoped exclusion tests.

import Testing
import Foundation
import CloudKit
@testable import ConvergenceKit
@testable import ConvergenceKitCloudKit
import SubstrateTypes


/// Multi-page fake that simulates pagination via moreComing signal.
///
/// Uses call-count to distinguish pages rather than CKServerChangeToken identity
/// because CKServerChangeToken is not constructible from arbitrary data in tests.
/// The pagination contract in ZoneSnapshot.swift only requires that the loop
/// continues when moreComing == true and stops when moreComing == false. The
/// changeToken value returned is nil in both pages; the loop passes it as-is
/// to the next call. fetchTokensReceived records what token each call received
/// so tests can assert the loop called fetchZoneChanges the correct number of times.
actor MultiPageFake: CloudKitDatabaseProtocol {
    private let page1: [CKRecord]
    private let page2: [CKRecord]
    private(set) var fetchCallCount = 0
    private(set) var fetchTokensReceived: [CKServerChangeToken?] = []

    init(page1: [CKRecord], page2: [CKRecord]) {
        self.page1 = page1
        self.page2 = page2
    }

    func fetchZoneChanges(
        inZoneWith zoneID: CKRecordZone.ID,
        since token: CKServerChangeToken?
    ) async throws -> CloudKitZoneChanges {
        fetchCallCount += 1
        fetchTokensReceived.append(token)
        if fetchCallCount == 1 {
            // First call: return page1 with moreComing=true to signal another page follows.
            // changeToken is nil — CKServerChangeToken is not constructible in tests.
            // The loop will pass nil to the second call; our fake uses call-count to
            // distinguish pages, not the token value, so this is correct.
            return CloudKitZoneChanges(
                modifiedRecords: page1,
                deletedRecordIDs: [],
                changeToken: nil,
                moreComing: true
            )
        } else {
            // Second (and any subsequent) call: return page2, moreComing=false to stop.
            return CloudKitZoneChanges(
                modifiedRecords: page2,
                deletedRecordIDs: [],
                changeToken: nil,
                moreComing: false
            )
        }
    }

    func modifyRecords(saving: [CKRecord], deleting: [CKRecord.ID],
                       savePolicy: CKModifyRecordsOperation.RecordSavePolicy,
                       atomically: Bool) async throws
    -> (saveResults: [CKRecord.ID: Result<CKRecord, any Error>],
        deleteResults: [CKRecord.ID: Result<Void, any Error>]) { ([:], [:]) }
    func fetch(withRecordIDs: [CKRecord.ID]) async throws -> [CKRecord.ID: Result<CKRecord, any Error>] { [:] }
    func modifyRecordZones(saving: [CKRecordZone], deleting: [CKRecordZone.ID]) async throws
    -> (saveResults: [CKRecordZone.ID: Result<CKRecordZone, any Error>], deleteResults: [CKRecordZone.ID: Result<Void, any Error>]) { ([:], [:]) }
    func modifySubscriptions(saving: [CKSubscription], deleting: [CKSubscription.ID]) async throws
    -> (saveResults: [CKSubscription.ID: Result<CKSubscription, any Error>], deleteResults: [CKSubscription.ID: Result<Void, any Error>]) { ([:], [:]) }
}
