// CloudZoneFake.swift
//
// Shared in-process CloudKit fake for two-estate convergence tests.
// Both estate engines inject one CloudZoneFake instance as their CloudKitDatabaseProtocol,
// giving them a common "cloud" without a network or iCloud container.
//
// Fault injection:
//   Attach a FaultInjector with setFaults(_:) to script failures on specific
//   operations. Slot-only saves do not consume modifyRecords faults.
//
// Call counters:
//   `callCount` counts every protocol call received, faulted or not. `dataModifyCallCount`
//   counts modifyRecords calls whose batch carried a data record. Tests read them to assert
//   whether a push reached CloudKit at a given point.
//
// The CloudKitDatabaseProtocol methods are extensions: modifyRecords in
// CloudZoneFake+ModifyRecords.swift, the others in
// CloudZoneFake+CloudKitDatabaseProtocol.swift. The stored state and clock(_:) are
// internal so those files can reach them.

import Foundation
import CloudKit
import ConvergenceKit
import SubstrateTypes
import ConvergenceKitCloudKit

// MARK: - CloudZoneFake

/// Sendable in-process CloudKit database shared by a fixture's two estates.
///
/// Stores slot-registry and application records without a network or iCloud account.
/// Zone fetches return the full current zone with a nil change token, not an
/// incremental history. Conditional saves compare record object identity, and data
/// saves use an HLC-aware merge; this is a test fake, not a full CloudKit emulator.
public actor CloudZoneFake: CloudKitDatabaseProtocol {

    /// Create an empty fake with no subscriptions or scripted faults.
    public init() {}

    static func clock(_ record: CKRecord) -> HLC {
        if let bytes = record[SyncMetadataField.hlc] as? Data,
           let value = try? HLC(wireBytes: Array(bytes)) { return value }
        return HLC(packed: UInt64(bitPattern: (record[SyncMetadataField.hlc] as? NSNumber)?.int64Value ?? 0))
    }

    // MARK: - Storage

    /// All records, keyed by CKRecord.ID.
    var store: [CKRecord.ID: CKRecord] = [:]

    /// ObjectIdentifier for each stored record; used for CAS semantics.
    var storedIdentifiers: [CKRecord.ID: ObjectIdentifier] = [:]

    /// Saved subscriptions, keyed by subscription ID.
    /// ZoneSubscription tests use this to assert idempotency and deregistration.
    var savedSubscriptions: [CKSubscription.ID: CKSubscription] = [:]

    /// Optional fault queue. Set before a test phase to script errors on
    /// specific operation targets; leave nil for the normal (no-fault) path.
    var faults: FaultInjector?

    // MARK: - Test helpers

    /// Legacy `CKRecord.ID` deletions (made outside the engine, e.g. in the
    /// CloudKit Dashboard) that `fetchZoneChanges` reports on every pull.
    var legacyDeletedIDs: [CKRecord.ID] = []

    /// Report `ids` as legacy deletions on every later `fetchZoneChanges`.
    public func setLegacyDeletions(_ ids: [CKRecord.ID]) {
        legacyDeletedIDs = ids
    }

    /// Set (or clear) the fault injector. Tests call this to script failures
    /// on specific operations. Must be called via `await` from outside the actor.
    public func setFaults(_ newFaults: FaultInjector?) {
        faults = newFaults
    }

    /// Every CloudKitDatabaseProtocol call received, faulted or not.
    public internal(set) var callCount = 0

    /// modifyRecords calls whose batch carried at least one data record (slot heartbeats excluded).
    public internal(set) var dataModifyCallCount = 0

    /// Pre-populate the store with a record, bypassing HLC-aware merge and CAS.
    /// Used to set up initial estate state in tests.
    public func seed(record: CKRecord) {
        store[record.recordID] = record
        storedIdentifiers[record.recordID] = ObjectIdentifier(record)
    }

    /// Remove a record without emitting a deletion event.
    /// Use `setLegacyDeletions` separately to report an external deletion on pulls.
    public func removeRecord(id: CKRecord.ID) {
        store.removeValue(forKey: id)
        storedIdentifiers.removeValue(forKey: id)
    }

    /// All data records across all zones (excludes slot-registry records).
    public func allDataRecords() -> [CKRecord] {
        store.values.filter { $0.recordType != SlotRecordMapping.recordType }
    }

    // MARK: - Subscription test helpers

    /// Number of subscriptions currently saved.
    var subscriptionCount: Int { savedSubscriptions.count }

    /// Return the saved subscription for a given ID, or nil.
    func subscription(withID id: CKSubscription.ID) -> CKSubscription? {
        savedSubscriptions[id]
    }

    // MARK: - Data record test helpers

    /// Data records filtered to a specific zone.
    public func dataRecords(in zoneID: CKRecordZone.ID) -> [CKRecord] {
        store.values.filter {
            $0.recordID.zoneID == zoneID && $0.recordType != SlotRecordMapping.recordType
        }
    }

    /// Number of data records in the store (for convergence assertions).
    public func dataRecordCount(in zoneID: CKRecordZone.ID) -> Int {
        store.values.filter {
            $0.recordID.zoneID == zoneID && $0.recordType != SlotRecordMapping.recordType
        }.count
    }
}
