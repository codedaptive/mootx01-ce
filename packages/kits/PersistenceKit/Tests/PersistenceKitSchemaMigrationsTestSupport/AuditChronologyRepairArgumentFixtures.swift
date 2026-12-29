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


    struct NullCase: Sendable, CustomTestStringConvertible {
        let name: String
        let split: [Int64?]
        let packed: Int64
        let expected: HLC

        var testDescription: String { name }
    }

    struct NonIntegerPackedCase: Sendable, CustomTestStringConvertible {
        let name: String
        let packedLiteral: String
        let storedText: String

        var testDescription: String { name }
    }

    enum RefusalShape: Sendable, CaseIterable, CustomTestStringConvertible {
        case completeTuple
        case nullTuple

        var split: [Int64?] {
            switch self {
            case .completeTuple: return [5, 5, 5]
            case .nullTuple: return [nil, nil, nil]
            }
        }

        var testDescription: String {
            switch self {
            case .completeTuple: return "NULL packed hlc, complete split tuple"
            case .nullTuple: return "NULL packed hlc, NULL split tuple"
            }
        }
    }

    enum StaleIndex: Sendable, CaseIterable, CustomTestStringConvertible {
        case chrono
        case rowChrono

        var name: String {
            switch self {
            case .chrono: return AuditRepairFixtures.chronoIndexName
            case .rowChrono: return AuditRepairFixtures.rowChronoIndexName
            }
        }

        var other: StaleIndex {
            switch self {
            case .chrono: return .rowChrono
            case .rowChrono: return .chrono
            }
        }

        var testDescription: String { name }
    }
}
