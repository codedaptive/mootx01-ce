// ZoneSnapshotFixtures.swift
//
// Shared helpers for the zone snapshot and push-proof tests (see ZoneSnapshotTests.swift):
// the test manifest and the record builders.

import Testing
import Foundation
import CloudKit
@testable import ConvergenceKit
@testable import ConvergenceKitCloudKit
import SubstrateTypes


// MARK: - Shared helpers

func testManifest(representation: HLCWireRepresentation = .fullWidthV2) -> SyncManifest {
    // The manifest declares the "items" table so that records created by makeRecord
    // (recordType = "snap_test_items") pass the manifest-scoping gate in takeZoneSnapshot.
    // Without this, all makeRecord records would be treated as non-manifest inhabitants
    // and excluded from inventory — which would break every existing snapshot test.
    SyncManifest(
        kitID: "snap_test",
        schemaVersion: 1,
        zoneIdentifier: "TestV2Zone",
        tables: [SyncedTable(name: "items", primaryKeyColumn: "id")],
        hlcWireRepresentation: representation
    )
}

/// Build a minimal encoded CKRecord for the given HLC and representation.
/// The record is valid for CKRecordMapping.decode (has moot_sync_hlc, schemaVersion, kitID).
func makeRecord(
    rowKey: UUID,
    hlc: HLC,
    representation: HLCWireRepresentation,
    zone: CKRecordZone.ID
) throws -> CKRecord {
    try CKRecordMapping.record(
        from: ["title": .text("test-\(rowKey.uuidString.prefix(4))")],
        table: "items",
        rowKey: rowKey,
        hlc: hlc,
        schemaVersion: 1,
        kitID: "snap_test",
        zone: zone,
        representation: representation
    )
}

// MARK: - (g) Manifest-scoped exclusion

/// Build a raw CKRecord that looks like a slot-registry entry.
///
/// Slot records carry four fields (device_uuid, epoch, last_active_hlc, claimed_at)
/// but NOT moot_sync_hlc. CKRecordMapping.decode would fail on them with
/// decodingFailure, which is exactly why takeZoneSnapshot must gate on
/// manifest-table membership before attempting decode.
///
/// Uses SlotRecordMapping.recordType ("ck_device_slot") — the actual constant
/// from Registry/SlotRecordMapping.swift — rather than a hardcoded string literal,
/// so the test stays correct if the constant ever changes.
func makeSlotRecord(slot: Int, zone: CKRecordZone.ID) -> CKRecord {
    let id = CKRecord.ID(recordName: "slot_\(slot)", zoneID: zone)
    let record = CKRecord(recordType: SlotRecordMapping.recordType, recordID: id)
    // Populate the four slot fields (from SlotRecordMapping.swift schema).
    // These fields do not include moot_sync_hlc — slot records are not
    // ConvergenceKit application rows and cannot be decoded by CKRecordMapping.
    record["device_uuid"] = UUID().uuidString as CKRecordValue
    record["epoch"] = Int64(1) as CKRecordValue
    record["last_active_hlc"] = Int64(0) as CKRecordValue
    record["claimed_at"] = "2026-08-21T00:00:00Z" as CKRecordValue
    return record
}

/// Build a raw CKRecord with an arbitrary foreign type (not in any manifest).
///
/// Simulates an unknown third-party record sharing the zone — something neither
/// the application manifest nor the slot registry owns.
func makeForeignRecord(recordType: String, zone: CKRecordZone.ID) -> CKRecord {
    let id = CKRecord.ID(recordName: UUID().uuidString, zoneID: zone)
    let record = CKRecord(recordType: recordType, recordID: id)
    record["some_field"] = "some_value" as CKRecordValue
    return record
}
