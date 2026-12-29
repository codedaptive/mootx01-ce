// DatasetIndexDeclaration.swift
//
// A single-column secondary index on a dataset table (`DatasetStore`).

import Foundation

/// Single-column secondary index for a dataset table.
///
/// Composite indexes are not supported (MX-TABULAR spec §1 Non-goals).
/// The index name is generated: `dsi_<uuid-no-hyphens>_<column>`.
/// The column name is user-supplied and validated before any DDL is emitted.
public struct DatasetIndexDeclaration: Sendable {
    /// Column to index. User-supplied; passes `validateSQLIdentifier`
    /// before any DDL is built.
    public let column: String

    /// Whether the index enforces uniqueness on the indexed column.
    public let unique: Bool

    public init(column: String, unique: Bool = false) {
        self.column = column
        self.unique = unique
    }
}
