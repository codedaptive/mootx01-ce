// TwoEstateFixture+SlotFencing.swift
//
// TwoEstateFixture helpers for SlotFencingScenarios: an epoch bump seeded into the
// shared cloud, and reads of the cloud's data records.

@testable import ConvergenceKitCloudKitTestSupport
import Testing
import Foundation
import CloudKit
import ConvergenceKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
@testable import ConvergenceKitCloudKit

// ─────────────────────────────────────────────────────────────────────────────
// MARK: - TwoEstateFixture extensions
//
// These methods inject test state directly into the shared CloudZoneFake,
// allowing the integration tests in SlotFencingScenarios to simulate epoch bumps
// (eviction by a third device) and query cloud data records through the fake's
// public helpers rather than its store.
// ─────────────────────────────────────────────────────────────────────────────

extension TwoEstateFixture {

    /// Seed a slot record with a bumped epoch into the shared cloud, bypassing CAS.
    /// Simulates another device evicting `slot` and re-owning it at the new epoch
    /// while this estate was inactive. After this, any engine still holding the old
    /// epoch will receive reenrollRequired from EpochFence on its next push.
    ///
    /// Uses `Self.zoneID` (the fixture's convergence zone) because the engines'
    /// EpochFence fetches slot records from that zone.
    func bumpSlotEpoch(slot: Int, to epoch: Int64) async {
        let recordID = SlotRecordMapping.recordID(slot: slot, zoneID: Self.zoneID)
        let record = CKRecord(recordType: SlotRecordMapping.recordType, recordID: recordID)
        // New owner UUID — another device took this slot after eviction.
        record["device_uuid"]     = UUID().uuidString as CKRecordValue
        record["epoch"]           = epoch as CKRecordValue
        record["last_active_hlc"] = Int64(0) as CKRecordValue
        // ISO8601 string: dates are stored as TEXT, never REAL.
        record["claimed_at"] = SlotRecordMapping.iso8601.string(from: Date()) as CKRecordValue
        await cloud.seed(record: record)
    }

    /// All non-slot CKRecords currently stored in the shared cloud.
    func allCloudDataRecords() async -> [CKRecord] {
        await cloud.allDataRecords()
    }
}
