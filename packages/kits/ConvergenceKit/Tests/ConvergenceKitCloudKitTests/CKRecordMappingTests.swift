// CKRecordMappingTests.swift
//
// Peer coverage for CKRecordMapping, DecodedRecord and SyncMeta: recordType
// formatting, recordID, and an in-memory CKRecord encode→decode round-trip. No live
// iCloud container or network; the CKRecord objects are built and read in process.
//
// Related suites live beside it: CorruptRemoteIdentityTests.swift (corrupt
// recordName rejection), LWWDurableHLCTests.swift (durable LWW HLC) and
// CKRecordTypeFidelityTests.swift (moot_sync_type_tags round-trips).

import Testing
import Foundation
import CloudKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import ConvergenceKit
@testable import ConvergenceKitCloudKit
@testable import ConvergenceKitCloudKitTestSupport

@Suite("CKRecord mapping")
struct CKRecordMappingTests {

    @Test("recordType is kitID + underscore + table name")
    func recordTypeFormat() {
        #expect(CKRecordMapping.recordType(kitID: "MyKit", table: "drawers") == "MyKit_drawers")
    }

    @Test("recordID carries the row key as its record name")
    func recordIDUsesRowKey() {
        let zoneID = CKRecordZone.ID(zoneName: "z", ownerName: CKCurrentUserDefaultName)
        let rowKey = UUID()
        let id = CKRecordMapping.recordID(rowKey: rowKey, zone: zoneID)
        #expect(id.recordName == rowKey.uuidString)
    }

    @Test("a record encodes and decodes back with metadata and values intact")
    func recordRoundtrip() throws {
        let zoneID = CKRecordZone.ID(zoneName: "z", ownerName: CKCurrentUserDefaultName)
        let rowKey = UUID()
        let hlc = HLC(physicalTime: 1000, logicalCount: 5, nodeID: 3)
        let values: [String: TypedValue] = [
            "note": .text("hello"),
            "count": .int(42)
        ]

        let record = try CKRecordMapping.record(
            from: values,
            table: "items",
            rowKey: rowKey,
            hlc: hlc,
            schemaVersion: 2,
            kitID: "MyKit",
            zone: zoneID
        )
        #expect(record.recordType == "MyKit_items")

        let decoded = try CKRecordMapping.decode(record)
        #expect(decoded.table == "items")
        #expect(decoded.rowKey == rowKey)
        #expect(decoded.kitID == "MyKit")
        #expect(decoded.schemaVersion == 2)
        #expect(decoded.values["note"] == .text("hello"))
        #expect(decoded.values["count"] == .int(42))

        // HLC survives the packed Int64 transit (48/12/4 bit layout).
        #expect(decoded.hlc.physicalTime == 1000)
        #expect(decoded.hlc.logicalCount == 5)
        #expect(decoded.hlc.nodeID == 3)
    }

    @Test("CloudKit wire metadata uses client-writable field names")
    func wireMetadataFieldNamesAreClientWritable() throws {
        let zoneID = CKRecordZone.ID(zoneName: "z", ownerName: CKCurrentUserDefaultName)
        let rowKey = UUID()
        let hlc = HLC(physicalTime: 1000, logicalCount: 5, nodeID: 3)
        let record = try CKRecordMapping.record(
            from: ["id": .uuid(rowKey)],
            table: "items",
            rowKey: rowKey,
            hlc: hlc,
            schemaVersion: 2,
            kitID: "MyKit",
            zone: zoneID,
            columnHLCs: ColumnHLCMap(entries: ["id": PackedHLC(hlc)])
        )
        let tombstone = CKRecordMapping.tombstoneRecord(
            rowKey: rowKey,
            table: "items",
            kitID: "MyKit",
            deleteHLC: hlc,
            schemaVersion: 2,
            zone: zoneID
        )

        let metadataKeys = Set(record.allKeys())
            .union(tombstone.allKeys())
            .subtracting(["id"])

        #expect(metadataKeys == [
            "moot_sync_hlc",
            "moot_sync_schema_version",
            "moot_sync_kit_id",
            "moot_sync_column_hlcs",
            "moot_sync_type_tags",
            "moot_sync_deleted",
        ])
        #expect(metadataKeys.allSatisfy { $0.first?.isLetter == true })
    }

    @Test("a live save clears the tombstone marker, so a changed-keys merge onto an earlier delete decodes live in both HLC representations")
    func liveSaveClearsTheTombstoneMarker() throws {
        let zoneID = CKRecordZone.ID(zoneName: "z", ownerName: CKCurrentUserDefaultName)
        for representation in [HLCWireRepresentation.legacyPacked, .fullWidthV2] {
            let rowKey = UUID()
            let deleteHLC = HLC(physicalTime: 1000, logicalCount: 1, nodeID: 3)
            let liveHLC = HLC(physicalTime: 2000, logicalCount: 0, nodeID: 3)

            // The stored server record after a pushed delete.
            let stored = CKRecordMapping.tombstoneRecord(
                rowKey: rowKey, table: "items", kitID: "MyKit",
                deleteHLC: deleteHLC, schemaVersion: 2, zone: zoneID, representation: representation)
            #expect((stored[SyncTombstone.deletedFieldKey] as? NSNumber)?.intValue == 1)

            // A later admitted live save for the same record ID.
            let live = try CKRecordMapping.record(
                from: ["note": .text("back")], table: "items", rowKey: rowKey,
                hlc: liveHLC, schemaVersion: 2, kitID: "MyKit", zone: zoneID, representation: representation)
            #expect((live[SyncTombstone.deletedFieldKey] as? NSNumber)?.intValue == 0,
                    "a live record writes the marker as 0 so the key is in its changed set")
            #expect(live.changedKeys().contains(SyncTombstone.deletedFieldKey))

            // Model the `.changedKeys` server merge: every changed key of the
            // live record overwrites the stored one.
            for key in live.changedKeys() {
                stored[key] = live[key]
            }
            let decoded = try CKRecordMapping.decode(stored, representation: representation)
            #expect(!decoded.isTombstone, "the merged record must decode live, not as a tombstone with the live HLC")
            #expect(decoded.hlc.physicalTime == 2000)
            #expect(decoded.values["note"] == .text("back"))
            #expect(decoded.values[SyncTombstone.deletedFieldKey] == nil, "sync metadata never reaches application values")
        }
    }

    @Test("future wire metadata namespace keys do not leak into application values")
    func futureMetadataKeyIsFiltered() throws {
        let zoneID = CKRecordZone.ID(zoneName: "z", ownerName: CKCurrentUserDefaultName)
        let rowKey = UUID()
        let record = try CKRecordMapping.record(
            from: ["note": .text("hello")],
            table: "items",
            rowKey: rowKey,
            hlc: HLC(physicalTime: 1000, logicalCount: 5, nodeID: 3),
            schemaVersion: 2,
            kitID: "MyKit",
            zone: zoneID
        )
        record["moot_sync_origin"] = "future-peer" as NSString

        let decoded = try CKRecordMapping.decode(record)

        #expect(decoded.values["note"] == .text("hello"))
        #expect(decoded.values["moot_sync_origin"] == nil)
    }

    @Test("application values cannot occupy the wire metadata namespace")
    func applicationMetadataCollisionIsRejected() {
        let zoneID = CKRecordZone.ID(zoneName: "z", ownerName: CKCurrentUserDefaultName)
        #expect(throws: SyncError.self) {
            try CKRecordMapping.record(
                from: ["moot_sync_origin": .text("application-value")],
                table: "items",
                rowKey: UUID(),
                hlc: HLC(physicalTime: 1000, logicalCount: 5, nodeID: 3),
                schemaVersion: 2,
                kitID: "MyKit",
                zone: zoneID
            )
        }
    }
}

// MARK: - SyncMeta preservation

extension CKRecordMappingTests {

    @Test("decode populates syncMeta and values contains no wire metadata keys")
    func syncMetaPreservedThroughDecode() throws {
        let zoneID = CKRecordZone.ID(zoneName: "z", ownerName: CKCurrentUserDefaultName)
        let rowKey = UUID()
        let hlc = HLC(physicalTime: 9000, logicalCount: 7, nodeID: 2)
        let record = try CKRecordMapping.record(
            from: ["x": .text("y")],
            table: "items",
            rowKey: rowKey,
            hlc: hlc,
            schemaVersion: 3,
            kitID: "K",
            zone: zoneID
        )
        let decoded = try CKRecordMapping.decode(record)

        // syncMeta carries all three fields correctly.
        #expect(decoded.syncMeta.hlc.physicalTime == 9000)
        #expect(decoded.syncMeta.hlc.logicalCount == 7)
        #expect(decoded.syncMeta.hlc.nodeID == 2)
        #expect(decoded.syncMeta.schemaVersion == 3)
        #expect(decoded.syncMeta.kitID == "K")

        // Values must not leak ConvergenceKit wire metadata keys.
        #expect(decoded.values[SyncMetadataField.hlc] == nil)
        #expect(decoded.values[SyncMetadataField.schemaVersion] == nil)
        #expect(decoded.values[SyncMetadataField.kitID] == nil)
    }
}
