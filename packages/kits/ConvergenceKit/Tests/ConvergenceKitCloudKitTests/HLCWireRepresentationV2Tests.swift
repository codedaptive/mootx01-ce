// HLCWireRepresentationV2Tests.swift
//
// HLCWireRepresentation test suite, group (a): legacy golden values. The
// default representation → moot_sync_hlc is packed Int64 NSNumber with correct
// 48/12/4 bit layout. Byte-identical to all pre-v2 zones.
//
// The other groups each have their own file:
//   (b) fullWidthV2 round-trips: FullWidthV2RoundTripTests.swift.
//   (c) Refusal matrix: RefusalMatrixTests.swift.
//   (d) Manifest default: ManifestDefaultTests.swift.
// The shared fixed row key is in HLCWireRepresentationTestSupport.swift.
//
// All tests use Swift Testing (import Testing) per repo convention.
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

// MARK: - Suite (a): Legacy golden values

@Suite("(a) Legacy golden values — legacyPacked default")
struct LegacyGoldenValueTests {

    /// Calling record(from:…) without representation uses the .legacyPacked default.
    /// moot_sync_hlc must be NSNumber, not Data.
    @Test("default representation → moot_sync_hlc is packed NSNumber")
    func defaultRepresentationProducesPackedNSNumber() throws {
        let hlc = HLC(physicalTime: 1_784_000_000_000, logicalCount: 1, nodeID: 3)
        let record = try CKRecordMapping.record(
            from: ["title": .text("hello")],
            table: "items",
            rowKey: fixedRowKey,
            hlc: hlc,
            schemaVersion: 1,
            kitID: "testkit",
            zone: testZone()
            // representation omitted → defaults to .legacyPacked
        )
        let rawHLC = record["moot_sync_hlc"]
        #expect(rawHLC is NSNumber, "legacyPacked: moot_sync_hlc must be NSNumber")
        #expect(!(rawHLC is Data), "legacyPacked: moot_sync_hlc must NOT be Data")
    }

    /// Verify the 48/12/4 bit layout: (phys & 0xFFFF_FFFF_FFFF) << 16 | (log & 0xFFF) << 4 | (node & 0xF).
    @Test("48/12/4 packed layout matches hand-computed expected value")
    func packedLayoutMatchesExpected() throws {
        // physicalTime=1000, logicalCount=2, nodeID=5
        // packed = (1000 << 16) | (2 << 4) | 5 = 65_536_037
        let hlc = HLC(physicalTime: 1000, logicalCount: 2, nodeID: 5)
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
        let packed = (record["moot_sync_hlc"] as? NSNumber)?.int64Value
        let expected: Int64 = (1000 << 16) | (2 << 4) | 5
        #expect(packed == expected, "packed Int64 must match 48/12/4 bit layout")
    }

    /// Round-trip: record(from:) + decode() under legacyPacked — HLC and values survive.
    @Test("legacyPacked round-trip preserves logicalCount ≤ 4095")
    func legacyRoundTripPreservesSmallLogicalCount() throws {
        let hlc = HLC(physicalTime: 1_700_000_000_000, logicalCount: 99, nodeID: 2)
        let record = try CKRecordMapping.record(
            from: ["score": .int(42)],
            table: "items",
            rowKey: fixedRowKey,
            hlc: hlc,
            schemaVersion: 1,
            kitID: "testkit",
            zone: testZone(),
            representation: .legacyPacked
        )
        let decoded = try CKRecordMapping.decode(record, representation: .legacyPacked)
        #expect(decoded.syncMeta.hlc.physicalTime == hlc.physicalTime)
        #expect(decoded.syncMeta.hlc.logicalCount == hlc.logicalCount)
        #expect(decoded.syncMeta.hlc.nodeID == hlc.nodeID)
        #expect(decoded.values["score"] == .int(42))
    }
}
