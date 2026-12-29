// NumericCellFixtures.swift
//
// The fixture table and column of InMemoryNumericComparisonTests, its cell and argument
// types, and the store-and-dataset fixture it reads.

import Testing
import Foundation
import PersistenceKit
@testable import PersistenceKitInMemory

/// The table every fixture here holds. Its key is TEXT `id` unless overridden.
let numericTableName = "m"

/// The column `name` of table `m`.
func numericCol(_ name: String) -> Column { Column(table: numericTableName, name: name) }

/// One predicate and the ids of the rows it must match.
struct NumericCell: Sendable, CustomTestStringConvertible {
    /// The cell's label in the test report.
    let name: String
    /// The predicate under test.
    let predicate: StoragePredicate
    /// The ids of the rows the predicate matches.
    let expected: Set<String>

    /// The label Swift Testing shows for this argument.
    var testDescription: String { name }
}

/// An integer and a float, and how the integer compares with the float: -1
/// below, 0 equal, 1 above.
struct NumericVector: Sendable, CustomTestStringConvertible {
    /// The vector's label in the test report.
    let name: String
    /// The integer side, compared exactly.
    let integer: Int64
    /// The float side.
    let float: Double
    /// The sign of the integer compared with the float: -1, 0 or 1.
    let relation: Int

    /// The label Swift Testing shows for this argument.
    var testDescription: String { name }
}

/// The NaN a row holds, paired with the NaN an operand or an `in` member holds.
struct NaNPair: Sendable, CustomTestStringConvertible {
    /// The pair's label in the test report.
    let name: String
    /// The NaN the row holds.
    let row: Double
    /// The NaN the operand or member holds.
    let other: Double

    /// The label Swift Testing shows for this argument.
    var testDescription: String { name }
}

/// The same rows held in table `m` of the row store and in a dataset.
struct NumericFixture {
    /// The store holding table `m` and the dataset.
    let storage: InMemoryStorage
    /// The id of the dataset holding the same rows.
    let dataset: UUID
}
