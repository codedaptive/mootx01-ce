// PostgreSQLSchemaEmitter+Alter.swift
//
// PostgreSQLSchemaEmitter DROP and ALTER statements for migrations.

import Foundation
import PersistenceKit

extension PostgreSQLSchemaEmitter {
    static func dropTableSQL(_ name: String) -> String {
        "DROP TABLE IF EXISTS \(SQLQuoting.identifier(name))"
    }

    static func dropIndexSQL(_ name: String) -> String {
        "DROP INDEX IF EXISTS \(SQLQuoting.identifier(name))"
    }

    static func addColumnSQL(table: String, column: ColumnDeclaration) -> String {
        // IF NOT EXISTS makes the operation idempotent (mirrors CREATE TABLE IF
        // NOT EXISTS): the fresh-DB path creates every table at the latest schema
        // before replaying migrations from version 0, so an addColumn migration
        // may target a column that already exists. PostgreSQL supports the guard
        // natively; SQLite/InMemory probe the existing columns instead.
        "ALTER TABLE \(SQLQuoting.identifier(table)) ADD COLUMN IF NOT EXISTS \(columnSQL(column))"
    }

    static func dropColumnSQL(table: String, columnName: String) -> String {
        // IF EXISTS: the same idempotence as addColumn, in reverse — a capsule
        // replaying a kit's ladder may find the column already dropped.
        "ALTER TABLE \(SQLQuoting.identifier(table)) DROP COLUMN IF EXISTS \(SQLQuoting.identifier(columnName))"
    }

    static func renameColumnSQL(table: String, from: String, to: String) -> String {
        "ALTER TABLE \(SQLQuoting.identifier(table)) RENAME COLUMN \(SQLQuoting.identifier(from)) TO \(SQLQuoting.identifier(to))"
    }
}
