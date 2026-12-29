// renderDatasetPredicate.swift
//
// Dataset StoragePredicate to a renumbered parameterized WHERE clause.

import Foundation
import PersistenceKit

// MARK: - Predicate rendering helper (dataset store — module private)

/// Render a `StoragePredicate` to a parameterized PostgreSQL WHERE clause,
/// appending bound values to `bindings` with `$startIndex`-based numbering.
///
/// Delegates to `PostgreSQLPredicateCompiler.compile` which validates all
/// predicate column names via `validateSQLIdentifier`. It uses the default
/// collation selection rather than the RowStore's declared-text range policy.
/// Renumbers `$N` placeholders starting at `startIndex`.
func renderDatasetPredicate(
    _ p: StoragePredicate,
    startIndex: Int,
    bindings: inout [TypedValue]
) throws -> String {
    let compiled = try PostgreSQLPredicateCompiler.compile(p)
    bindings.append(contentsOf: compiled.bindings)
    return renumberPlaceholders(compiled.sql, count: compiled.bindings.count, startIndex: startIndex)
}
