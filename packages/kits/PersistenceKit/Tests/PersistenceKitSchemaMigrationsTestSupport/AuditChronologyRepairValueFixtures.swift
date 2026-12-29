import PersistenceKitSchemaMigrations
import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitTestSupport
import PersistenceKitSQLiteConfig
@testable import PersistenceKitSQLite
import SQLCipher

enum AuditRepairFixtures {


    static let estateText = "00000000-0000-0000-0000-00000000E57A"

    static let fixedRepairNow = ISO8601.date(epochMilliseconds: 1_700_000_000_123)

    static let chronoIndexName = "_storagekit_audit_chrono"
    static let rowChronoIndexName = "_storagekit_audit_row_chrono"
    static let chronoIndexNames = ["_storagekit_audit_chrono", "_storagekit_audit_row_chrono"]

    static let rowChronoDDL = #"CREATE INDEX "_storagekit_audit_row_chrono" ON "_storagekit_audit" ("row_id", "physical_time", "logical_count", "node_id")"#
    static let chronoDDL = #"CREATE INDEX "_storagekit_audit_chrono" ON "_storagekit_audit" ("physical_time", "logical_count", "node_id")"#
    static let wrongCoverageChronoDDL = #"CREATE INDEX "_storagekit_audit_chrono" ON "_storagekit_audit" ("physical_time", "logical_count")"#

    static let packedFirst: Int64 = 1_000_000_000_000 | (3 << 40) | (7 << 56)
    static let packedPhysicalZero: Int64 = (2 << 40) | (1 << 56)
    static let packedFullWidth: Int64 = (1_700_000_000_000_000 & 0xFF_FFFF_FFFF) | (7 << 40) | (3 << 56)
    static let packedNegativeNode: Int64 = 1000 | (2 << 40) | Int64(bitPattern: UInt64(200) << 56)

    static let historicalChronology: [HLC] = [
        HLC(physicalTime: 0, logicalCount: 0, nodeID: 0),
        HLC(physicalTime: 0, logicalCount: 2, nodeID: 1),
        HLC(physicalTime: 42, logicalCount: 1, nodeID: 2),
        HLC(physicalTime: 1_000_000_000_000, logicalCount: 3, nodeID: 7),
        HLC(physicalTime: 1_700_000_000_000_000, logicalCount: 7, nodeID: 3),
    ]

    static let reserve12PackedRow1: Int64 = (7 << 56) | (3 << 40) | 1_000_000_000_000
    static let reserve12PackedRow2: Int64 = (2 << 56) | (1 << 40) | 42

    static let reserve12ContentSQL = """
        SELECT "event_id" || '|' || "estate_uuid" || '|' || "row_id" || '|' || "verb" || '|' || "actor" || '|' || quote("reason") || '|' || quote("before_adj") || '|' || quote("before_op") || '|' || quote("before_pv") || '|' || quote("before_udc") || '|' || quote("before_qid") || '|' || "after_adj" || '|' || "after_op" || '|' || "after_pv" || '|' || "after_udc" || '|' || "after_qid" || '|' || typeof("hlc") || ':' || CAST("hlc" AS TEXT) FROM "_storagekit_audit" NOT INDEXED ORDER BY "event_id"
        """

    static let reserve12Content: [String] = [
        "0000000A-0000-4000-9000-00000000E001|0000000A-0000-4000-A000-000000000001|0000000A-0000-4000-8000-000000000001|insert|reserve12-fixture|NULL|NULL|NULL|NULL|NULL|NULL|0|0|0|0|0|integer:\(AuditRepairFixtures.reserve12PackedRow1)",
        "0000000A-0000-4000-9000-00000000E002|0000000A-0000-4000-A000-000000000001|0000000A-0000-4000-8000-000000000002|insert|reserve12-fixture|NULL|NULL|NULL|NULL|NULL|NULL|0|0|0|0|0|integer:\(AuditRepairFixtures.reserve12PackedRow2)",
    ]

    static let nullCases: [NullCase] = [
        NullCase(name: "physical_time NULL, packed nonzero", split: [nil, 9, 9],
                 packed: AuditRepairFixtures.packedFirst,
                 expected: HLC(physicalTime: 1_000_000_000_000, logicalCount: 3, nodeID: 7)),
        NullCase(name: "logical_count NULL, packed nonzero", split: [9, nil, 9],
                 packed: AuditRepairFixtures.packedFirst,
                 expected: HLC(physicalTime: 1_000_000_000_000, logicalCount: 3, nodeID: 7)),
        NullCase(name: "node_id NULL, packed nonzero", split: [9, 9, nil],
                 packed: AuditRepairFixtures.packedFirst,
                 expected: HLC(physicalTime: 1_000_000_000_000, logicalCount: 3, nodeID: 7)),
        NullCase(name: "physical_time NULL, packed zero", split: [nil, 9, 9], packed: 0,
                 expected: HLC(physicalTime: 0, logicalCount: 0, nodeID: 0)),
        NullCase(name: "logical_count NULL, packed zero", split: [9, nil, 9], packed: 0,
                 expected: HLC(physicalTime: 0, logicalCount: 0, nodeID: 0)),
        NullCase(name: "node_id NULL, packed zero", split: [9, 9, nil], packed: 0,
                 expected: HLC(physicalTime: 0, logicalCount: 0, nodeID: 0)),
        NullCase(name: "physical_time NULL, packed node byte 200", split: [nil, 9, 9],
                 packed: AuditRepairFixtures.packedNegativeNode,
                 expected: HLC(physicalTime: 1000, logicalCount: 2, nodeID: -56)),
    ]

    static let nonIntegerPackedCases: [NonIntegerPackedCase] = [
        NonIntegerPackedCase(name: "TEXT packed hlc", packedLiteral: "'abc'", storedText: "'abc'"),
        NonIntegerPackedCase(name: "invalid UTF-8 TEXT packed hlc", packedLiteral: "CAST(X'FF' AS TEXT)", storedText: "'\u{FFFD}'"),
        NonIntegerPackedCase(name: "REAL packed hlc", packedLiteral: "0.5", storedText: "0.5"),
        NonIntegerPackedCase(name: "BLOB packed hlc", packedLiteral: "X'01'", storedText: "X'01'"),
    ]
}
