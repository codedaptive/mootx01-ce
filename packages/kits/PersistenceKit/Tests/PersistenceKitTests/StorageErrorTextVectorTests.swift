import Foundation
import PersistenceKit
import Testing

struct StorageErrorTextVectorTests {
    @Test func storageErrorTextMatchesTheSharedVector() throws {
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .appendingPathComponent("../Conformance/storage_error_text.tsv")
            .standardizedFileURL
        let text = try String(contentsOf: url, encoding: .utf8)
        let rows = text.split(separator: "\n").filter { !$0.hasPrefix("#") }
        #expect(rows.count == 48)
        var cases = Set<String>()
        for row in rows {
            let cells = row.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            guard cells.count == 5 else {
                Issue.record("Expected five cells: \(row)")
                continue
            }
            let decoded = cells.map { $0.removingPercentEncoding }
            guard let name = decoded[0], let a = decoded[1], let b = decoded[2],
                  let c = decoded[3], let expected = decoded[4] else {
                Issue.record("Invalid percent encoding: \(row)")
                continue
            }
            cases.insert(name)
            let error: StorageError
            switch name {
            case "notAPersistenceKitStore": error = .notAPersistenceKitStore(location: a)
            case "backendUnavailable": error = .backendUnavailable(reason: a)
            case "schemaMismatch": error = .schemaMismatch(expected: try #require(Int(a)), actual: try #require(Int(b)))
            case "migrationFailed": error = .migrationFailed(version: try #require(Int(a)), reason: b)
            case "storageLayoutRequiresMigration":
                error = .storageLayoutRequiresMigration(storedVersion: try #require(Int(a)), currentVersion: try #require(Int(b)))
            case "frozenSchemaRequiresMigration":
                error = .frozenSchemaRequiresMigration(kitID: a, storedVersion: try #require(Int(b)), declaredVersion: try #require(Int(c)))
            case "constraintViolation": error = .constraintViolation(detail: a)
            case "poolExhausted": error = .poolExhausted(timeout: try #require(Double(a)))
            case "transactionConflict": error = .transactionConflict(detail: a)
            case "transactionEnded": error = .transactionEnded(detail: a)
            case "typeMismatch": error = .typeMismatch(column: a, expected: try #require(ColumnType(rawValue: b)), actual: c)
            case "rowNotFound": error = .rowNotFound(table: a, key: b)
            case "duplicateKey": error = .duplicateKey(table: a, key: b)
            case "invalidQuery": error = .invalidQuery(detail: a)
            case "appendOnlyViolation": error = .appendOnlyViolation(table: a)
            case "backendError": error = .backendError(underlying: a)
            case "corruptStoredValue": error = .corruptStoredValue(table: a, column: b, storedText: c)
            case "invalidConfiguration": error = .invalidConfiguration(reason: a)
            case "featureGated": error = .featureGated(feature: a)
            case "invalidIdentifier": error = .invalidIdentifier(name: a)
            case "undeclaredColumn": error = .undeclaredColumn(table: a, column: b)
            case "sqliteInitializeFailed": error = .sqliteInitializeFailed(rc: try #require(Int32(a)))
            default:
                Issue.record("Unknown case: \(row)")
                continue
            }
            #expect(Array(String(describing: error).utf8) == Array(expected.utf8), "Row: \(row)")
        }
        #expect(cases.count == 22)
    }
}
