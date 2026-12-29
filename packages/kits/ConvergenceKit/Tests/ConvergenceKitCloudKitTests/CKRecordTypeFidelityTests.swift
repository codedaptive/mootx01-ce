// CKRecordTypeFidelityTests.swift
//
// Type-tag fidelity: CKRecordMapping writes a moot_sync_type_tags JSON map for
// lossy discriminators (.uuid, .bitmap, .hlc, .json, .fingerprint) and restores them
// at decode time. Each lossy case has its own round-trip test.

import Testing
import Foundation
import CloudKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import ConvergenceKit
@testable import ConvergenceKitCloudKit
@testable import ConvergenceKitCloudKitTestSupport

// MARK: - Type-tag fidelity round-trip tests

/// Verifies that the moot_sync_type_tags map written by record(from:) is consumed
/// by decode(_:) to restore the exact TypedValue discriminator for every lossy
/// CKRecord case. Each test: encode a single-column record, decode it, assert
/// type equality (discriminator) and byte equality (value content).
@Suite("CKRecord type-tag fidelity (P4-M2)")
struct CKRecordTypeFidelityTests {

    private let zoneID = CKRecordZone.ID(
        zoneName: "test-zone",
        ownerName: CKCurrentUserDefaultName
    )
    private let hlc = HLC(physicalTime: 500, logicalCount: 0, nodeID: 1)

    private func roundTrip(
        column: String,
        value: TypedValue
    ) throws -> TypedValue? {
        let rowKey = UUID()
        let record = try CKRecordMapping.record(
            from: [column: value],
            table: "test",
            rowKey: rowKey,
            hlc: hlc,
            schemaVersion: 1,
            kitID: "TK",
            zone: zoneID
        )
        let decoded = try CKRecordMapping.decode(record)
        return decoded.values[column]
    }

    @Test(".uuid round-trips through CKRecord with discriminator restored by tag map")
    func uuidRoundTrip() throws {
        let u = UUID()
        let result = try roundTrip(column: "col", value: .uuid(u))
        // Without tag map: would decode as .text(u.uuidString). With tag map: .uuid(u).
        #expect(result == .uuid(u),
                "uuid discriminator must be restored by moot_sync_type_tags; got \(String(describing: result))")
    }

    @Test(".bitmap round-trips through CKRecord with discriminator restored by tag map")
    func bitmapRoundTrip() throws {
        let bm = Int64(0b1010_0101)
        let result = try roundTrip(column: "col", value: .bitmap(bm))
        // Without tag map: would decode as .int(bm). With tag map: .bitmap(bm).
        #expect(result == .bitmap(bm),
                "bitmap discriminator must be restored by moot_sync_type_tags; got \(String(describing: result))")
    }

    @Test(".hlc round-trips through CKRecord with discriminator and value restored by tag map")
    func hlcRoundTrip() throws {
        let h = HLC(physicalTime: 1_234_567, logicalCount: 3, nodeID: 7)
        let result = try roundTrip(column: "col", value: .hlc(h))
        // Without tag map: would decode as .int(packed). With tag map: .hlc(h).
        if case .hlc(let decoded) = result {
            #expect(decoded.physicalTime == h.physicalTime,
                    "hlc physicalTime must survive CKRecord round-trip via tag map")
            #expect(decoded.logicalCount == h.logicalCount)
            #expect(decoded.nodeID == h.nodeID)
        } else {
            Issue.record("expected .hlc, got \(String(describing: result))")
        }
    }

    @Test(".json round-trips through CKRecord with discriminator restored by tag map")
    func jsonRoundTrip() throws {
        let jsonBytes = Data(#"{"k":"v"}"#.utf8)
        let result = try roundTrip(column: "col", value: .json(jsonBytes))
        // Without tag map: would decode as .text or .blob. With tag map: .json.
        if case .json(let decodedData) = result {
            #expect(decodedData == jsonBytes,
                    "json bytes must be byte-identical after CKRecord round-trip via tag map")
        } else {
            Issue.record("expected .json, got \(String(describing: result))")
        }
    }

    @Test(".fingerprint round-trips through CKRecord with discriminator restored by tag map")
    func fingerprintRoundTrip() throws {
        let fp = Fingerprint256(block0: 0xAABB, block1: 0xCCDD, block2: 0xEEFF, block3: 0x1122)
        let result = try roundTrip(column: "col", value: .fingerprint(fp))
        // Without tag map: would decode as .blob(32 bytes). With tag map: .fingerprint(fp).
        if case .fingerprint(let decoded) = result {
            #expect(decoded.block0 == fp.block0, "block0 must survive round-trip")
            #expect(decoded.block1 == fp.block1, "block1 must survive round-trip")
            #expect(decoded.block2 == fp.block2, "block2 must survive round-trip")
            #expect(decoded.block3 == fp.block3, "block3 must survive round-trip")
        } else {
            Issue.record("expected .fingerprint, got \(String(describing: result))")
        }
    }

    @Test("non-lossy discriminators round-trip without a tag map entry")
    func nonLossyDiscriminatorsRoundTrip() throws {
        // These cases must round-trip correctly without any moot_sync_type_tags assistance.
        let rowKey = UUID()
        let record = try CKRecordMapping.record(
            from: [
                "t": .text("hello"),
                "i": .int(42),
                "f": .float(3.14),
                "b": .bool(true),
                "d": .blob(Data([0x01, 0x02])),
                "ts": .timestamp(Date(timeIntervalSince1970: 1_000_000)),
            ],
            table: "test",
            rowKey: rowKey,
            hlc: hlc,
            schemaVersion: 1,
            kitID: "TK",
            zone: zoneID
        )
        let decoded = try CKRecordMapping.decode(record)
        #expect(decoded.values["t"] == .text("hello"))
        #expect(decoded.values["i"] == .int(42))
        #expect(decoded.values["f"] == .float(3.14))
        #expect(decoded.values["b"] == .bool(true))
        #expect(decoded.values["d"] == .blob(Data([0x01, 0x02])))
        // timestamp: compared within 1 ms because the value round-trips through NSDate.
        if case .timestamp(let t) = decoded.values["ts"] {
            #expect(abs(t.timeIntervalSince1970 - 1_000_000) < 0.001,
                    "timestamp must survive CKRecord round-trip")
        } else {
            Issue.record("expected .timestamp, got \(String(describing: decoded.values["ts"]))")
        }
    }

    @Test("mixed lossy and non-lossy columns in one record all round-trip correctly")
    func mixedColumnsRoundTrip() throws {
        let u = UUID()
        let bm = Int64(0xFF_00)
        let jsonBytes = Data(#"{"x":1}"#.utf8)
        let rowKey = UUID()
        let record = try CKRecordMapping.record(
            from: [
                "uid":   .uuid(u),
                "flags": .bitmap(bm),
                "note":  .text("mixed"),
                "count": .int(7),
                "data":  .json(jsonBytes),
            ],
            table: "test",
            rowKey: rowKey,
            hlc: hlc,
            schemaVersion: 1,
            kitID: "TK",
            zone: zoneID
        )
        let decoded = try CKRecordMapping.decode(record)
        #expect(decoded.values["uid"]   == .uuid(u),       "uuid must be restored in mixed record")
        #expect(decoded.values["flags"] == .bitmap(bm),    "bitmap must be restored in mixed record")
        #expect(decoded.values["note"]  == .text("mixed"), "text must round-trip in mixed record")
        #expect(decoded.values["count"] == .int(7),        "int must round-trip in mixed record")
        if case .json(let d) = decoded.values["data"] {
            #expect(d == jsonBytes, "json bytes must be byte-identical in mixed record")
        } else {
            Issue.record("expected .json, got \(String(describing: decoded.values["data"]))")
        }
    }

    // MARK: - columnHLCs wire round-trip at real magnitude

    /// A column HLC whose `physicalTime` is above 2^40 - 1 must survive the production
    /// `moot_sync_column_hlcs` wire path byte-exact: `JSONEncoder` into the record as
    /// NSData, then `JSONDecoder` on decode. The persist path is covered by
    /// `ColumnHLCFullWidthRoundTripTests`.
    ///
    /// The wire path is full-width by construction: `PackedHLC` is a plain Codable struct
    /// with an `Int64` physicalTime. The row-grain `moot_sync_hlc` field uses the 48-bit
    /// `CKRecordMapping.packed` encoding, which truncates above 2^48 ms. The magnitudes
    /// here sit below that bound, so this test does not detect such a change.
    @Test("columnHLCs with physicalTime above the 40-bit truncation ceiling survive the CKRecord wire round-trip byte-exact")
    func columnHLCsRealMagnitudeWireRoundTrip() throws {
        let zoneID = CKRecordZone.ID(zoneName: "z", ownerName: CKCurrentUserDefaultName)
        let rowKey = UUID()
        // Wall-clock-scale physicalTime values (ms since the Unix epoch), above the 40 bits
        // that HLC.packed keeps.
        let truncationCeiling: Int64 = 0xFF_FFFF_FFFF
        let noteHLC = HLC(physicalTime: 1_784_477_500_577, logicalCount: 1, nodeID: 3)
        let scoreHLC = HLC(physicalTime: 1_784_477_440_577, logicalCount: 0, nodeID: 7)
        #expect(noteHLC.physicalTime > truncationCeiling, "test precondition: real magnitude")
        #expect(scoreHLC.physicalTime > truncationCeiling, "test precondition: real magnitude")
        let columnHLCs = ColumnHLCMap(entries: [
            "note":  PackedHLC(noteHLC),
            "score": PackedHLC(scoreHLC),
        ])

        let record = try CKRecordMapping.record(
            from: ["note": .text("hi"), "score": .int(1)],
            table: "items",
            rowKey: rowKey,
            hlc: HLC(physicalTime: 1_784_477_500_577, logicalCount: 1, nodeID: 3),
            schemaVersion: 1,
            kitID: "TK",
            zone: zoneID,
            columnHLCs: columnHLCs
        )
        let decoded = try CKRecordMapping.decode(record)

        let decodedNote = try #require(decoded.columnHLCs?.entries["note"])
        let decodedScore = try #require(decoded.columnHLCs?.entries["score"])
        #expect(decodedNote.physicalTime == noteHLC.physicalTime, "physicalTime must survive the wire round-trip byte-exact")
        #expect(decodedNote.logicalCount == noteHLC.logicalCount)
        #expect(decodedNote.nodeID == noteHLC.nodeID)
        #expect(decodedScore.physicalTime == scoreHLC.physicalTime, "physicalTime must survive the wire round-trip byte-exact")
        #expect(decodedScore.logicalCount == scoreHLC.logicalCount)
        #expect(decodedScore.nodeID == scoreHLC.nodeID)
    }
}
