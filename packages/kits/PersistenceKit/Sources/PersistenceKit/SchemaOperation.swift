// SchemaOperation.swift
//
// The operations a migration hop carries.

import Foundation

public enum SchemaOperation: Sendable {
    case createTable(TableDeclaration)
    case dropTable(name: String)
    case addColumn(table: String, column: ColumnDeclaration)
    case dropColumn(table: String, columnName: String)
    case renameColumn(table: String, from: String, to: String)
    case addIndex(IndexDeclaration)
    case dropIndex(name: String)
    case custom(sqlite: String?, postgresql: String?)  // Per-backend SQL escape hatch
    /// Rebuild `name` to its CURRENT declaration, carrying every stored row
    /// across. This is how a constraint that only a CREATE TABLE can express
    /// (a column that shipped nullable and is now NOT NULL) reaches an
    /// existing table: SQLite has no ALTER COLUMN, so the backend performs the
    /// documented twelve-step rebuild (create the declared layout under a
    /// temporary name, copy the columns both layouts share, drop the old
    /// table, rename, recreate the table's append-only triggers and every
    /// index declared for it, all inside one savepoint); PostgreSQL applies
    /// `ALTER COLUMN ... SET NOT NULL` for each declared non-nullable column.
    /// The in-memory backend already holds the current declaration and does
    /// nothing. Idempotent: rebuilding a table that already matches its
    /// declaration leaves it byte-for-byte the same. The hop that carries it
    /// must repair every row the new constraint would reject BEFORE this
    /// operation, or the rebuild fails and the hop rolls back.
    case rebuildTable(name: String)
}
