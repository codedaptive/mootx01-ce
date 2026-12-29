// FullWidthV2RoundTripTests.swift
//
// HLCWireRepresentation group (b): fullWidthV2 round-trips. logicalCount > 4095
// (which silently truncates under legacyPacked), large physicalTime, all nodeID
// nibble values, tombstone HLC, TypedValue.hlc columns.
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

/// physicalTime above the 40-bit HLC.packed range (0xFF_FFFF_FFFF = 1099511627775).
/// Representative of a real 2026-ish wall-clock millisecond value.
private let realPhysicalTime: Int64 = 1_784_477_500_577

// MARK: - Suite (b): fullWidthV2 round-trips

@Suite("(b) fullWidthV2 round-trips — lossless, logicalCount > 4095")
struct FullWidthV2RoundTripTests {

    /// The core v2 contract: logicalCount 70000 (above 4095) must survive byte-exact.
    @Test("logicalCount 70000 round-trips byte-exact under fullWidthV2")
    func logicalCountOverflowRoundTrip() throws {
        // logicalCount = 70_000, well above the 12-bit (4095) legacyPacked ceiling.
        let hlc = HLC(physicalTime: realPhysicalTime, logicalCount: 70_000, nodeID: 7)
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
        // The field must be Data (16 bytes), not NSNumber.
        let rawHLC = record["moot_sync_hlc"]
        #expect(rawHLC is Data, "fullWidthV2: moot_sync_hlc must be Data not NSNumber")
        let hlcData = try #require(rawHLC as? Data)
        #expect(hlcData.count == 16, "wireBytes must be exactly 16 bytes")

        let decoded = try CKRecordMapping.decode(record, representation: .fullWidthV2)
        #expect(decoded.syncMeta.hlc.physicalTime == hlc.physicalTime, "physicalTime must be byte-exact")
        #expect(decoded.syncMeta.hlc.logicalCount == hlc.logicalCount, "logicalCount 70000 must survive fullWidthV2")
        #expect(decoded.syncMeta.hlc.nodeID == hlc.nodeID, "nodeID must be byte-exact")
    }

    /// Shows that legacyPacked truncates logicalCount, which fullWidthV2 avoids.
    @Test("logicalCount 70000 DOES truncate under legacyPacked — documents the gap fullWidthV2 fixes")
    func legacyPackedTruncatesLargeLogicalCount() throws {
        let hlc = HLC(physicalTime: 1_000_000_000, logicalCount: 70_000, nodeID: 1)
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
        let decoded = try CKRecordMapping.decode(record, representation: .legacyPacked)
        // legacyPacked truncates logicalCount to 12 bits: 70_000 & 0xFFF = 70_000 % 4096
        let truncated = Int32(70_000 & 0xFFF)
        #expect(decoded.syncMeta.hlc.logicalCount == truncated, "legacyPacked must truncate 70000 to 12-bit value")
        #expect(decoded.syncMeta.hlc.logicalCount != hlc.logicalCount, "legacyPacked MUST lose logicalCount above 4095")
    }

    /// Large physicalTime (real 2026-ish wall-clock) round-trips byte-exact under fullWidthV2.
    @Test("large physicalTime (2026 real magnitude) round-trips byte-exact under fullWidthV2")
    func largePhysicalTimeRoundTrip() throws {
        let hlc = HLC(physicalTime: realPhysicalTime, logicalCount: 50_000, nodeID: 5)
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
        let decoded = try CKRecordMapping.decode(record, representation: .fullWidthV2)
        #expect(decoded.syncMeta.hlc.physicalTime == realPhysicalTime, "physicalTime must be byte-exact")
        #expect(decoded.syncMeta.hlc.logicalCount == 50_000, "logicalCount must survive fullWidthV2")
        #expect(decoded.syncMeta.hlc.nodeID == 5, "nodeID must be byte-exact")
    }

    /// All 16 valid nodeID nibble values (0–15) round-trip byte-exact under fullWidthV2.
    @Test("all nodeID nibble values 0–15 round-trip byte-exact under fullWidthV2")
    func allNodeIDsRoundTrip() throws {
        for nodeID in Int32(0)...Int32(15) {
            let hlc = HLC(physicalTime: 1_000_000_000, logicalCount: 70_000, nodeID: nodeID)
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
            let decoded = try CKRecordMapping.decode(record, representation: .fullWidthV2)
            #expect(decoded.syncMeta.hlc.nodeID == nodeID, "nodeID must round-trip byte-exact")
            #expect(decoded.syncMeta.hlc.logicalCount == 70_000, "logicalCount must be preserved for each nodeID")
        }
    }

    /// Tombstone: delete HLC with logicalCount > 4095 round-trips byte-exact under fullWidthV2.
    @Test("tombstone moot_sync_hlc with logicalCount > 4095 round-trips byte-exact under fullWidthV2")
    func tombstoneHLCRoundTrip() throws {
        let deleteHLC = HLC(physicalTime: realPhysicalTime, logicalCount: 99_999, nodeID: 3)
        let tombstone = CKRecordMapping.tombstoneRecord(
            rowKey: fixedRowKey,
            table: "items",
            kitID: "testkit",
            deleteHLC: deleteHLC,
            schemaVersion: 1,
            zone: testZone(),
            representation: .fullWidthV2
        )
        let rawHLC = tombstone["moot_sync_hlc"]
        #expect(rawHLC is Data, "fullWidthV2 tombstone: moot_sync_hlc must be Data")
        let hlcData = try #require(rawHLC as? Data)
        #expect(hlcData.count == 16, "wireBytes must be exactly 16 bytes")

        let decoded = try CKRecordMapping.decode(tombstone, representation: .fullWidthV2)
        #expect(decoded.isTombstone, "tombstone marker must survive decode")
        #expect(decoded.syncMeta.hlc.physicalTime == deleteHLC.physicalTime, "tombstone physicalTime byte-exact")
        #expect(decoded.syncMeta.hlc.logicalCount == deleteHLC.logicalCount, "tombstone logicalCount 99999 must survive")
        #expect(decoded.syncMeta.hlc.nodeID == deleteHLC.nodeID, "tombstone nodeID byte-exact")
    }

    /// TypedValue.hlc column with logicalCount > 4095 round-trips through assign/decode.
    @Test("TypedValue.hlc column with logicalCount > 4095 round-trips byte-exact under fullWidthV2")
    func typedValueHLCColumnRoundTrip() throws {
        let columnHLC = HLC(physicalTime: 1_784_000_000_000, logicalCount: 65_535, nodeID: 9)
        let rowHLC = HLC(physicalTime: 1_784_000_000_001, logicalCount: 1, nodeID: 9)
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
        // The TypedValue.hlc column must be stored as 16-byte Data.
        let rawColumn = record["updated_at"]
        #expect(rawColumn is Data, "fullWidthV2: TypedValue.hlc column must be Data not NSNumber")

        // Round-trip decode restores .hlc discriminator via type-tag map.
        let decoded = try CKRecordMapping.decode(record, representation: .fullWidthV2)
        guard case .hlc(let restored) = decoded.values["updated_at"] else {
            Issue.record("TypedValue.hlc column must decode back to .hlc")
            return
        }
        #expect(restored.physicalTime == columnHLC.physicalTime, "column physicalTime byte-exact")
        #expect(restored.logicalCount == columnHLC.logicalCount, "column logicalCount 65535 must survive fullWidthV2")
        #expect(restored.nodeID == columnHLC.nodeID, "column nodeID byte-exact")
    }

    /// Multiple TypedValue.hlc columns in one record all round-trip independently.
    @Test("multiple TypedValue.hlc columns all round-trip byte-exact under fullWidthV2")
    func multipleHLCColumnsRoundTrip() throws {
        let hlc1 = HLC(physicalTime: 1_784_000_000_000, logicalCount: 65_535, nodeID: 1)
        let hlc2 = HLC(physicalTime: 1_784_000_000_001, logicalCount: 70_000, nodeID: 2)
        let rowHLC = HLC(physicalTime: 1_784_000_000_002, logicalCount: 1, nodeID: 1)
        let record = try CKRecordMapping.record(
            from: ["created_at": .hlc(hlc1), "modified_at": .hlc(hlc2)],
            table: "items",
            rowKey: fixedRowKey,
            hlc: rowHLC,
            schemaVersion: 1,
            kitID: "testkit",
            zone: testZone(),
            representation: .fullWidthV2
        )
        let decoded = try CKRecordMapping.decode(record, representation: .fullWidthV2)

        guard case .hlc(let restored1) = decoded.values["created_at"] else {
            Issue.record("created_at must decode as .hlc")
            return
        }
        guard case .hlc(let restored2) = decoded.values["modified_at"] else {
            Issue.record("modified_at must decode as .hlc")
            return
        }
        #expect(restored1.logicalCount == hlc1.logicalCount, "created_at logicalCount must be byte-exact")
        #expect(restored2.logicalCount == hlc2.logicalCount, "modified_at logicalCount must be byte-exact")
    }
}
