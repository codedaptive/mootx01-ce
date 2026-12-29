// NullCellFixtures.swift
//
// The cell type of InMemoryNullSemanticsTests, its fixture table and column, and the
// builder that pairs a cell with its `not`.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
@testable import PersistenceKitInMemory

/// One predicate and the ids of the fixture rows it must match.
struct NullCell: Sendable, CustomTestStringConvertible {
    /// The cell's label in the test report.
    let name: String
    /// The predicate under test.
    let predicate: StoragePredicate
    /// The ids of the fixture rows the predicate matches.
    let expected: Set<String>

    /// The label Swift Testing shows for this argument.
    var testDescription: String { name }
}

/// The fixture row-store table.
let nullsTableName = "t"

/// The column `name` of the fixture table `t`. The dataset cells reuse the
/// same predicates: the InMemory backends resolve a predicate column by its
/// name alone, as the Rust twin's dataset probe does with its `nulls` columns.
func nullsCol(_ name: String) -> Column { Column(table: nullsTableName, name: name) }

/// Every fixture row.
let allRows: Set<String> = ["n1", "n2", "sn", "ab"]

/// The cell `predicate` matching `expected`, and its twin `not(predicate)`
/// matching `notExpected`. On the NULL rows (`sn`, `ab`) a leaf that is
/// UNKNOWN is in neither set, which is what separates UNKNOWN from FALSE: a
/// FALSE leaf's row would reappear under `not`.
func both(
    _ name: String, _ predicate: StoragePredicate, _ expected: Set<String>, not notExpected: Set<String>
) -> [NullCell] {
    [
        NullCell(name: name, predicate: predicate, expected: expected),
        NullCell(name: "not(\(name))", predicate: .not(predicate), expected: notExpected),
    ]
}
