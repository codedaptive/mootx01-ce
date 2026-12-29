// ProjectedStateFixtures.swift

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitReplication
import PersistenceKitTestSupport

// MARK: - Projected state helpers

/// Query all rows from a table and return them sorted by a stable key for comparison.
/// Sorts by the string representation of the first value in the row to make
/// cross-backend comparison order-independent.
func sortedRows(from storage: any Storage, table: String) async throws -> [[String: TypedValue]] {
    let rows = try await storage.rowStore.query(table: table, where: nil, orderBy: [], limit: nil, offset: nil)
    return rows.map { $0.values }.sorted { lhs, rhs in
        let lk = lhs.keys.sorted().map { "\($0)=\(lhs[$0]!)" }.joined()
        let rk = rhs.keys.sorted().map { "\($0)=\(rhs[$0]!)" }.joined()
        return lk < rk
    }
}

/// Compare two row dicts for value-equality on all non-generated columns,
/// AND assert the generated column value matches what the expression would produce.
/// This validates both that the replication didn't write the generated column
/// directly AND that the destination computed it correctly from the base columns.
func assertRowsMatch(
    _ sourceRow: [String: TypedValue],
    _ destRow: [String: TypedValue],
    generatedColumnNames: Set<String>,
    schema: SchemaDeclaration
) {
    // All base columns must match exactly.
    for (key, value) in sourceRow where !generatedColumnNames.contains(key) {
        #expect(
            destRow[key] == value,
            "Column '\(key)' value mismatch: source=\(value) destination=\(destRow[key] as Any)"
        )
    }

    // Generated columns must be present in the destination (backend computed them)
    // and their value must be consistent with the expression evaluated against the
    // source base columns.
    for table in schema.tables {
        for genCol in table.generatedColumns {
            if generatedColumnNames.contains(genCol.name) {
                #expect(
                    destRow[genCol.name] != nil,
                    "Generated column '\(genCol.name)' missing from destination row"
                )
                // Evaluate the expression against the source row (which lacks the
                // generated column in the values dict we pass — the source row
                // returned from query INCLUDES the generated column, but we pass
                // the filtered values, so we must evaluate against the full source row).
                let expected = genCol.expression.evaluate(sourceRow)
                if let destValue = destRow[genCol.name] {
                    switch destValue {
                    case .int(let i):
                        #expect(i == expected, "Generated column '\(genCol.name)' wrong value: expected \(expected), got \(i)")
                    case .bitmap(let i):
                        #expect(i == expected, "Generated column '\(genCol.name)' wrong value: expected \(expected), got \(i)")
                    default:
                        break
                    }
                }
            }
        }
    }
}
