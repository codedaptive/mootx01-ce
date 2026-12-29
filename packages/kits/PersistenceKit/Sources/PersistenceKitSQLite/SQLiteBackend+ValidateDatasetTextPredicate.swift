import Foundation
import PersistenceKit

extension SQLiteBackend {
    func validateDatasetTextPredicate(table: String, predicate: StoragePredicate?) throws {
        try validateTextPredicateColumns(
            table: table, predicate: predicate, actualName: SQLiteSchema.nativeType
        ) { column in
            try catalogColumnTypes(table)?[column]
        }
    }
}
