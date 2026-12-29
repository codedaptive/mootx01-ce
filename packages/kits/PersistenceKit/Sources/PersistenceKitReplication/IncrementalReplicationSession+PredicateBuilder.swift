// IncrementalReplicationSession+PredicateBuilder.swift
//
// Primary-key predicate builder for the incremental sync cycle.

import Foundation
import PersistenceKit
import SubstrateTypes

extension IncrementalReplicationSession {

    // MARK: - Predicate builder

    /// Build a predicate selecting a row by its exact primary-key values.
    /// Multiple PK columns are combined with AND.
    ///
    /// Column.table is the table name extracted from the dirty-key's table field.
    /// The predicate compiler uses Column.name for the SQL column reference;
    /// Column.table is advisory (used in error messages), so passing the actual
    /// table name here is strictly correct.
    func pkPredicate(for pkValues: [String: TypedValue], table: String) -> StoragePredicate {
        let clauses = pkValues.sorted(by: { $0.key < $1.key }).map { (col, val) -> StoragePredicate in
            .eq(Column(table: table, name: col), val)
        }
        return StoragePredicate.all(clauses)
    }
}
