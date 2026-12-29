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


    struct SplitLayout: Sendable, CustomTestStringConvertible {
        let missing: [String]

        var testDescription: String {
            missing.isEmpty ? "complete split layout" : "missing \(missing.joined(separator: ", "))"
        }

        var present: [String] {
            AuditRepairFixtures.splitColumnNames.filter { !missing.contains($0) }
        }

        static let all: [SplitLayout] = [
            SplitLayout(missing: ["physical_time"]),
            SplitLayout(missing: ["logical_count"]),
            SplitLayout(missing: ["node_id"]),
            SplitLayout(missing: ["physical_time", "logical_count"]),
            SplitLayout(missing: ["physical_time", "node_id"]),
            SplitLayout(missing: ["logical_count", "node_id"]),
            SplitLayout(missing: ["physical_time", "logical_count", "node_id"]),
            SplitLayout(missing: []),
        ]
    }

    struct PushRow: Sendable {
        let id: UUID
        let packedLiteral: String
        let split: [String: Int64]
        let expected: [Int64]
    }

    struct LedgerEntry: Sendable {
        let kitID: String
        let appliedLiteral: String
    }

    struct PackedIndex: Sendable {
        let name: String
        let columns: [String]
        let ddl: String
    }

    struct PushIndexCase: Sendable, CustomTestStringConvertible {
        let name: String
        let hasReason: Bool
        let packedIndexes: [String]

        var testDescription: String { name }

        static let all: [PushIndexCase] = [
            PushIndexCase(name: "reason column alone", hasReason: false, packedIndexes: []),
            PushIndexCase(name: "row_hlc packed index alone", hasReason: true,
                          packedIndexes: ["_storagekit_audit_row_hlc"]),
            PushIndexCase(name: "hlc packed index alone", hasReason: true,
                          packedIndexes: ["_storagekit_audit_hlc"]),
        ]
    }

    enum PushEstateKind: Sendable, CaseIterable, CustomTestStringConvertible {
        case legacy
        case healthy

        var testDescription: String {
            switch self {
            case .legacy: return "legacy estate, second repair"
            case .healthy: return "healthy estate, ordinary open"
            }
        }
    }
}
