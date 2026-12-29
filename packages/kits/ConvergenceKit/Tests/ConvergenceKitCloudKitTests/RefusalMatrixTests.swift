// RefusalMatrixTests.swift
//
// HLCWireRepresentation group (c): refusal matrix. fullWidthV2 decode of packed
// NSNumber → error; wrong-length Data → error; legacyPacked decode of 16-byte
// Data → error; mixed TypedValue.hlc representation → error.
//
// CKRecord is exercised through CKRecordMapping's public API without hitting
// live CloudKit — in-process only.

import Testing
import Foundation
import CloudKit
@testable import ConvergenceKit
@testable import ConvergenceKitCloudKit
import SubstrateTypes

// MARK: - Helpers

private func testZone() -> CKRecordZone.ID {
    CKRecordZone.ID(zoneName: "TestZone", ownerName: CKCurrentUserDefaultName)
}

// MARK: - Suite (c): Refusal matrix

@Suite("(c) Refusal matrix — mixed representation rejected, wrong-length Data rejected")
struct RefusalMatrixTests {

    /// fullWidthV2 decode of a legacyPacked NSNumber moot_sync_hlc → error (fail closed).
    @Test("fullWidthV2 decode of packed NSNumber moot_sync_hlc throws decodingFailure")
    func fullWidthV2RejectsPackedNSNumber() throws {
        let hlc = HLC(physicalTime: 1_000_000, logicalCount: 1, nodeID: 1)
        // Encode with legacyPacked: moot_sync_hlc is NSNumber.
        let record = try CKRecordMapping.record(
            from: [:],
            table: "items",
            rowKey: fixedRowKey,
            hlc: hlc,
            schemaVersion: 1,
            kitID: "testkit",
            zone: testZone(),
            representation: .legacyPacked
        )
        // fullWidthV2 decode must reject the NSNumber (not Data).
        #expect(throws: (any Error).self, "fullWidthV2 must reject legacyPacked NSNumber moot_sync_hlc") {
            try CKRecordMapping.decode(record, representation: .fullWidthV2)
        }
    }

    /// legacyPacked decode of a fullWidthV2 Data moot_sync_hlc → error (fail closed).
    @Test("legacyPacked decode of 16-byte Data moot_sync_hlc throws decodingFailure")
    func legacyPackedRejects16ByteData() throws {
        let hlc = HLC(physicalTime: 1_000_000, logicalCount: 70_000, nodeID: 1)
        // Encode with fullWidthV2: moot_sync_hlc is 16-byte Data.
        let record = try CKRecordMapping.record(
            from: [:],
            table: "items",
            rowKey: fixedRowKey,
            hlc: hlc,
            schemaVersion: 1,
            kitID: "testkit",
            zone: testZone(),
            representation: .fullWidthV2
        )
        // legacyPacked decode must reject the Data (not NSNumber).
        #expect(throws: (any Error).self, "legacyPacked must reject fullWidthV2 16-byte Data moot_sync_hlc") {
            try CKRecordMapping.decode(record, representation: .legacyPacked)
        }
    }

    /// Wrong-length Data (8 bytes) for moot_sync_hlc → error under fullWidthV2.
    @Test("fullWidthV2 decode of 8-byte Data moot_sync_hlc throws decodingFailure")
    func wrongLength8BytesThrows() throws {
        let record = CKRecord(
            recordType: "testkit_items",
            recordID: CKRecord.ID(recordName: fixedRowKey.uuidString, zoneID: testZone())
        )
        record["moot_sync_hlc"] = Data(repeating: 0xAB, count: 8) as NSData
        record["moot_sync_schema_version"] = NSNumber(value: 1)
        record["moot_sync_kit_id"] = "testkit" as NSString
        #expect(throws: (any Error).self, "wrong-length 8-byte Data for moot_sync_hlc must throw") {
            try CKRecordMapping.decode(record, representation: .fullWidthV2)
        }
    }

    /// Wrong-length Data (15 bytes) for moot_sync_hlc → error under fullWidthV2.
    @Test("fullWidthV2 decode of 15-byte Data moot_sync_hlc throws decodingFailure")
    func wrongLength15BytesThrows() throws {
        let record = CKRecord(
            recordType: "testkit_items",
            recordID: CKRecord.ID(recordName: fixedRowKey.uuidString, zoneID: testZone())
        )
        record["moot_sync_hlc"] = Data(repeating: 0xAB, count: 15) as NSData
        record["moot_sync_schema_version"] = NSNumber(value: 1)
        record["moot_sync_kit_id"] = "testkit" as NSString
        #expect(throws: (any Error).self, "wrong-length 15-byte Data for moot_sync_hlc must throw") {
            try CKRecordMapping.decode(record, representation: .fullWidthV2)
        }
    }

    /// Wrong-length Data (17 bytes) for moot_sync_hlc → error under fullWidthV2.
    @Test("fullWidthV2 decode of 17-byte Data moot_sync_hlc throws decodingFailure")
    func wrongLength17BytesThrows() throws {
        let record = CKRecord(
            recordType: "testkit_items",
            recordID: CKRecord.ID(recordName: fixedRowKey.uuidString, zoneID: testZone())
        )
        record["moot_sync_hlc"] = Data(repeating: 0xAB, count: 17) as NSData
        record["moot_sync_schema_version"] = NSNumber(value: 1)
        record["moot_sync_kit_id"] = "testkit" as NSString
        #expect(throws: (any Error).self, "wrong-length 17-byte Data for moot_sync_hlc must throw") {
            try CKRecordMapping.decode(record, representation: .fullWidthV2)
        }
    }

    /// Mixed TypedValue.hlc column: legacyPacked zone, but column is 16-byte Data → error.
    @Test("legacyPacked decode of TypedValue.hlc column stored as Data throws decodingFailure")
    func legacyPackedRejectsBlobHLCColumn() throws {
        let columnHLC = HLC(physicalTime: 1_000_000, logicalCount: 1, nodeID: 1)
        let rowHLC = HLC(physicalTime: 1_000_001, logicalCount: 1, nodeID: 1)
        // Encode with fullWidthV2: TypedValue.hlc column stored as 16-byte Data.
        let record = try CKRecordMapping.record(
            from: ["updated_at": .hlc(columnHLC)],
            table: "items",
            rowKey: fixedRowKey,
            hlc: rowHLC,
            schemaVersion: 1,
            kitID: "testkit",
            zone: testZone(),
            representation: .fullWidthV2
        )
        // Patch moot_sync_hlc to a valid legacyPacked NSNumber so the metadata field
        // passes; only the type-tag "hlc" column restoration path must fail.
        record["moot_sync_hlc"] = CKRecordMapping.packed(rowHLC) as NSNumber

        #expect(throws: (any Error).self, "legacyPacked must reject blob-form TypedValue.hlc column") {
            try CKRecordMapping.decode(record, representation: .legacyPacked)
        }
    }

    /// Mixed TypedValue.hlc column: fullWidthV2 zone, but column is packed NSNumber → error.
    @Test("fullWidthV2 decode of TypedValue.hlc column stored as packed NSNumber throws decodingFailure")
    func fullWidthV2RejectsIntHLCColumn() throws {
        let columnHLC = HLC(physicalTime: 1_000_000, logicalCount: 1, nodeID: 1)
        let rowHLC = HLC(physicalTime: 1_000_001, logicalCount: 1, nodeID: 1)
        // Encode with legacyPacked: TypedValue.hlc column stored as NSNumber.
        let record = try CKRecordMapping.record(
            from: ["updated_at": .hlc(columnHLC)],
            table: "items",
            rowKey: fixedRowKey,
            hlc: rowHLC,
            schemaVersion: 1,
            kitID: "testkit",
            zone: testZone(),
            representation: .legacyPacked
        )
        // Patch moot_sync_hlc to valid fullWidthV2 Data so the metadata field passes;
        // only the type-tag "hlc" column restoration path must fail.
        record["moot_sync_hlc"] = Data(rowHLC.wireBytes) as NSData

        #expect(throws: (any Error).self, "fullWidthV2 must reject packed-NSNumber TypedValue.hlc column") {
            try CKRecordMapping.decode(record, representation: .fullWidthV2)
        }
    }
}
