import CloudKit
import ConvergenceKitCloudKit
import ConvergenceKitCloudKitTestSupport

actor HeldCloudDatabase: CloudKitDatabaseProtocol {
    private let base = CloudZoneFake()
    private var first = true
    private var continuation: CheckedContinuation<Void, Never>?
    private let reached: AsyncStream<Void>
    private let signal: AsyncStream<Void>.Continuation

    init() { (reached, signal) = AsyncStream.makeStream() }
    func waitUntilReached() async { for await _ in reached { break } }
    func release() { continuation?.resume(); continuation = nil }

    func modifyRecordZones(saving zones: [CKRecordZone], deleting ids: [CKRecordZone.ID]) async throws
        -> (saveResults: [CKRecordZone.ID: Result<CKRecordZone, any Error>], deleteResults: [CKRecordZone.ID: Result<Void, any Error>]) {
        if first {
            first = false
            await withCheckedContinuation { continuation = $0; signal.yield() }
        }
        return try await base.modifyRecordZones(saving: zones, deleting: ids)
    }
    func modifyRecords(saving records: [CKRecord], deleting ids: [CKRecord.ID],
                       savePolicy: CKModifyRecordsOperation.RecordSavePolicy, atomically: Bool) async throws
        -> (saveResults: [CKRecord.ID: Result<CKRecord, any Error>], deleteResults: [CKRecord.ID: Result<Void, any Error>]) {
        try await base.modifyRecords(saving: records, deleting: ids, savePolicy: savePolicy, atomically: atomically)
    }
    func fetch(withRecordIDs ids: [CKRecord.ID]) async throws -> [CKRecord.ID: Result<CKRecord, any Error>] {
        try await base.fetch(withRecordIDs: ids)
    }
    func fetchZoneChanges(inZoneWith id: CKRecordZone.ID, since token: CKServerChangeToken?) async throws -> CloudKitZoneChanges {
        try await base.fetchZoneChanges(inZoneWith: id, since: token)
    }
    func modifySubscriptions(saving subscriptions: [CKSubscription], deleting ids: [CKSubscription.ID]) async throws
        -> (saveResults: [CKSubscription.ID: Result<CKSubscription, any Error>], deleteResults: [CKSubscription.ID: Result<Void, any Error>]) {
        try await base.modifySubscriptions(saving: subscriptions, deleting: ids)
    }
}
