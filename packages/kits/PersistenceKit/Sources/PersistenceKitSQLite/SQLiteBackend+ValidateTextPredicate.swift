import Foundation
import PersistenceKit

extension SQLiteBackend {
    func validateTextPredicate(table: String, predicate: StoragePredicate?) throws {
        try validateTextPredicateColumns(table: table, predicate: predicate) { column in
            declaredColumnType(schema: tableDeclarations[table]?.table, columnName: column)
        }
    }
}
