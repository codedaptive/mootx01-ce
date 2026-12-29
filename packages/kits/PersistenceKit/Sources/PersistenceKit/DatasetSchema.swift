// DatasetSchema.swift
//
// The column declarations and optional primary key of a dataset table
// (`DatasetStore`).

import Foundation

/// Column declarations and optional primary-key designation for a dataset table.
///
/// Column names are user-supplied (from `moot_file_dataset` and CSV headers)
/// and become SQL identifiers in `CREATE TABLE` DDL. Every column name is
/// validated against `[A-Za-z_][A-Za-z0-9_]*` before any DDL is emitted.
public struct DatasetSchema: Sendable {
    /// Declared columns. Each `ColumnDeclaration.name` is user-supplied and
    /// passes `validateSQLIdentifier` before DDL is built.
    public let columns: [ColumnDeclaration]

    /// Optional primary-key column name.
    ///
    /// When non-nil the named column carries a PRIMARY KEY constraint in the
    /// CREATE TABLE DDL, and `appendRows` pre-sorts rows ascending by this
    /// column's value before insertion so rowid assignment tracks key order.
    ///
    /// When nil the backend uses its synthetic key (SQLite rowid; Postgres
    /// `bigint generated always as identity`). `appendRows` inserts rows in
    /// call-site order without pre-sorting.
    public let primaryKeyColumn: String?

    public init(columns: [ColumnDeclaration], primaryKeyColumn: String? = nil) {
        self.columns = columns
        self.primaryKeyColumn = primaryKeyColumn
    }
}
