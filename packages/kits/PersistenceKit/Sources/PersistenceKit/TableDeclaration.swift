// TableDeclaration.swift
//
// One table of a schema declaration.

import Foundation

public struct TableDeclaration: Sendable {
    public let name: String
    public let columns: [ColumnDeclaration]
    public let primaryKey: [String]
    public let uniqueConstraints: [[String]]
    /// Computed columns whose value is derived from an expression
    /// over other columns in the same row. SQLite and PostgreSQL
    /// emit native STORED generated columns; InMemory materializes
    /// them on every row write. Index a generated column with an
    /// ordinary IndexDeclaration that names it.
    public let generatedColumns: [GeneratedColumn]
    /// When true, the table rejects UPDATE and DELETE. SQLite emits
    /// a BEFORE UPDATE / BEFORE DELETE trigger pair that aborts;
    /// PostgreSQL attaches a BEFORE UPDATE OR DELETE trigger that
    /// raises; InMemory rejects in RowStore.update / delete with
    /// StorageError.appendOnlyViolation. INSERT remains allowed.
    public let appendOnly: Bool
    /// When true, the hash-on-write hook computes a ContentHash for
    /// every insert, update, and upsert on this table's rows. The
    /// hash is supplied by a `ContentHashProvider` callback injected
    /// into `HashingRowStore`; PersistenceKit does not import
    /// SubstrateLib or SubstrateKernel. Non-hashable tables (the
    /// default) pass through writes unmodified.
    public let hashable: Bool

    public init(
        name: String,
        columns: [ColumnDeclaration],
        primaryKey: [String],
        uniqueConstraints: [[String]] = [],
        generatedColumns: [GeneratedColumn] = [],
        appendOnly: Bool = false,
        hashable: Bool = false
    ) {
        self.name = name
        self.columns = columns
        self.primaryKey = primaryKey
        self.uniqueConstraints = uniqueConstraints
        self.generatedColumns = generatedColumns
        self.appendOnly = appendOnly
        self.hashable = hashable
    }

    /// The names a projected read may name: every declared column and every
    /// generated column, and nothing else. The declaration adds no implicit
    /// columns, so a name such as `rowid` or `keyID` is in this set only when
    /// the declaration lists it. This is the `declared` argument that every
    /// backend hands to `validateProjectedColumns`.
    package var projectableColumnNames: Set<String> {
        Set(columns.map(\.name)).union(generatedColumns.map(\.name))
    }
}
