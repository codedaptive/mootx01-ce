import PersistenceKitSchemaMigrations
import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitTestSupport
import PersistenceKitSQLiteConfig
@testable import PersistenceKitSQLite
import SQLCipher

extension AuditRepairFixtures {


    static let splitColumnNames = ["physical_time", "logical_count", "node_id"]
    static let packedIndexNames = ["_storagekit_audit_row_hlc", "_storagekit_audit_hlc"]
    static let packedIndexDefinitions: [PackedIndex] = [
        PackedIndex(name: "_storagekit_audit_row_hlc", columns: ["row_id", "hlc"],
                    ddl: #"CREATE INDEX "_storagekit_audit_row_hlc" ON "_storagekit_audit" ("row_id", "hlc")"#),
        PackedIndex(name: "_storagekit_audit_hlc", columns: ["hlc"],
                    ddl: #"CREATE INDEX "_storagekit_audit_hlc" ON "_storagekit_audit" ("hlc")"#),
    ]

    static let packedExact40: Int64 = (1 << 40) - 1
    static let packedExact16: Int64 = (65_535 << 40) | 1
    static let packedSigned8: Int64 = Int64(bitPattern: UInt64(0x80) << 56) | 5

    static let integerZeroLedger: [LedgerEntry] = [
        LedgerEntry(kitID: "zero_integer", appliedLiteral: "0"),
    ]

    static let timestampLedger: [LedgerEntry] = [
        LedgerEntry(kitID: "zero_integer", appliedLiteral: "0"),
        LedgerEntry(kitID: "epoch_text", appliedLiteral: "'1970-01-01T00:00:00.000Z'"),
        LedgerEntry(kitID: "positive_ms", appliedLiteral: "1700000000123"),
        LedgerEntry(kitID: "negative_ms", appliedLiteral: "-1"),
        LedgerEntry(kitID: "negative_1001_ms", appliedLiteral: "-1001"),
        LedgerEntry(kitID: "text_kept", appliedLiteral: "'2026-01-01T00:00:00.000Z'"),
    ]

    static let badPackedCases: [NonIntegerPackedCase] = [
        NonIntegerPackedCase(name: "NULL packed hlc", packedLiteral: "NULL", storedText: "NULL"),
        NonIntegerPackedCase(name: "TEXT packed hlc", packedLiteral: "'abc'", storedText: "'abc'"),
        NonIntegerPackedCase(name: "REAL packed hlc", packedLiteral: "0.5", storedText: "0.5"),
        NonIntegerPackedCase(name: "BLOB packed hlc", packedLiteral: "X'01'", storedText: "X'01'"),
    ]
}
