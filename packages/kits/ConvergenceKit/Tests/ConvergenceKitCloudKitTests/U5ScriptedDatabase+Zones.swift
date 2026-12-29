// U5ScriptedDatabase: zone changes, zone saves and subscription saves.
@testable import ConvergenceKitCloudKitTestSupport
import CloudKit
@testable import ConvergenceKit
import Foundation
import Testing
@testable import ConvergenceKitCloudKit

extension U5ScriptedDatabase {
    func fetchZoneChanges(
        inZoneWith zoneID: CKRecordZone.ID,
        since _: CKServerChangeToken?
    ) async throws -> CloudKitZoneChanges {
        CloudKitZoneChanges(
            modifiedRecords: records.values.filter { $0.recordID.zoneID == zoneID },
            deletedRecordIDs: [],
            changeToken: nil
        )
    }

    func modifyRecordZones(
        saving recordZonesToSave: [CKRecordZone],
        deleting recordZoneIDsToDelete: [CKRecordZone.ID]
    ) async throws -> (
        saveResults: [CKRecordZone.ID: Result<CKRecordZone, any Error>],
        deleteResults: [CKRecordZone.ID: Result<Void, any Error>]
    ) {
        zoneSaveBatches.append(recordZonesToSave.map(\.zoneID))
        return (
            Dictionary(uniqueKeysWithValues: recordZonesToSave.map { ($0.zoneID, .success($0)) }),
            Dictionary(uniqueKeysWithValues: recordZoneIDsToDelete.map { ($0, .success(())) })
        )
    }

    func modifySubscriptions(
        saving subscriptionsToSave: [CKSubscription],
        deleting subscriptionIDsToDelete: [CKSubscription.ID]
    ) async throws -> (
        saveResults: [CKSubscription.ID: Result<CKSubscription, any Error>],
        deleteResults: [CKSubscription.ID: Result<Void, any Error>]
    ) {
        (
            Dictionary(uniqueKeysWithValues: subscriptionsToSave.map {
                ($0.subscriptionID, .success($0))
            }),
            Dictionary(uniqueKeysWithValues: subscriptionIDsToDelete.map {
                ($0, .success(()))
            })
        )
    }
}
