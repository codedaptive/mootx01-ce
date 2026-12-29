// datasetTableName.swift
//
// The backing table name of a dataset (`DatasetStore`).

import Foundation

/// Derive the backing table name for a dataset UUID.
///
/// Pattern: `ds_` + UUID hex digits with hyphens stripped. The `ds_` prefix
/// starts with a letter (satisfying the first-character rule); the remaining
/// 32 hex digits (a-f, 0-9) satisfy subsequent-character rules. The result
/// passes `validateSQLIdentifier`; it is quoted through `SQLQuoting.identifier`
/// at every SQL site like any other table name.
///
/// Example:
///   `550e8400-e29b-41d4-a716-446655440000` → `ds_550e8400e29b41d4a716446655440000`
///
/// Table names are generated internally; column names are validated separately.
public func datasetTableName(_ id: UUID) -> String {
    // Lower-case hex, hyphens removed; `ds_` prefix gives first-char letter.
    "ds_" + id.uuidString.replacingOccurrences(of: "-", with: "").lowercased()
}
