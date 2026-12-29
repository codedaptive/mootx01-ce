// SQLiteBackend+SchemaOperations.swift
//
// The backend's schema operations and table rebuild.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteBackend {
    package func applyOperation(_ op: SchemaOperation, schema: SchemaDeclaration) throws {
        switch op {
        case .createTable(let decl):
            try connection.exec(SQLiteSchema.createTable(decl))
            for trigger in SQLiteSchema.appendOnlyTriggers(decl) {
                try connection.exec(trigger)
            }
        case .dropTable(let name):
            try connection.exec("DROP TABLE IF EXISTS \(SQLQuoting.identifier(name))")
        case .addColumn(let table, let column):
            // Idempotent (mirrors CREATE TABLE IF NOT EXISTS): the fresh-DB path
            // creates every table at the latest schema before replaying migrations
            // from version 0, so an addColumn migration may target a column that
            // already exists. SQLite has no ADD COLUMN IF NOT EXISTS, so probe the
            // table's existing columns and skip when the column is already present.
            if try columnExists(table: table, column: column.name) { break }
            var sql = "ALTER TABLE \(SQLQuoting.identifier(table)) ADD COLUMN \(SQLQuoting.identifier(column.name)) \(SQLiteSchema.nativeType(column.type))"
            if !column.nullable { sql += " NOT NULL DEFAULT " + SQLiteSchema.literalSQL(column.defaultValue ?? .null) }
            try connection.exec(sql)
        case .dropColumn(let table, let columnName):
            // Idempotent, the addColumn rule in reverse: a migration capsule
            // replays a kit's ladder on estates that may already carry the
            // drop (a fresh estate creates the latest layout, a re-run of the
            // capsule finds the column gone). SQLite has no DROP COLUMN IF
            // EXISTS, so probe the table's columns and skip when absent.
            if try !columnExists(table: table, column: columnName) { break }
            try connection.exec("ALTER TABLE \(SQLQuoting.identifier(table)) DROP COLUMN \(SQLQuoting.identifier(columnName))")
        case .renameColumn(let table, let from, let to):
            try connection.exec("ALTER TABLE \(SQLQuoting.identifier(table)) RENAME COLUMN \(SQLQuoting.identifier(from)) TO \(SQLQuoting.identifier(to))")
        case .addIndex(let decl):
            try connection.exec(try SQLiteSchema.createIndex(decl))
        case .dropIndex(let name):
            try connection.exec("DROP INDEX IF EXISTS \(SQLQuoting.identifier(name))")
        case .custom(let sqliteSQL, _):
            if let sql = sqliteSQL { try connection.exec(sql) }
        case .rebuildTable(let name):
            try rebuildTable(named: name, schema: schema)
        }
    }

    /// The twelve-step rebuild SQLite documents for a change only CREATE
    /// TABLE can express (see `SchemaOperation.rebuildTable`). The declared
    /// layout is created under a temporary name, the stored columns both
    /// layouts share are copied (PRAGMA table_info lists stored columns only,
    /// so generated columns recompute), the old table is dropped, the new one
    /// takes its name, and the table's append-only triggers and every index
    /// declared for it — in the schema's index list or added by a ladder hop
    /// — are recreated, because DROP TABLE took them with the old table. One
    /// savepoint makes the whole rebuild atomic inside the hop's transaction.
    private func rebuildTable(named name: String, schema: SchemaDeclaration) throws {
        guard let declared = schema.tables.first(where: { $0.name == name })
            ?? tableDeclarations[name]?.table else {
            throw StorageError.invalidQuery(detail: "rebuildTable: table \(name) is not declared")
        }
        let temporary = "\(name)__rebuild"
        var stored: [String] = []
        let probe = try connection.prepare("PRAGMA table_info(\(SQLQuoting.identifier(name)))")
        while try probe.step() {
            if let column = probe.columnText(1) { stored.append(column) }
        }
        probe.finalize()
        let carried = declared.columns.map(\.name).filter { stored.contains($0) }
        let list = carried.map { SQLQuoting.identifier($0) }.joined(separator: ", ")
        let temporaryDeclaration = TableDeclaration(
            name: temporary, columns: declared.columns, primaryKey: declared.primaryKey,
            uniqueConstraints: declared.uniqueConstraints, generatedColumns: declared.generatedColumns,
            appendOnly: declared.appendOnly, hashable: declared.hashable)
        let ladderIndices = schema.migrations.flatMap(\.operations).compactMap { op -> IndexDeclaration? in
            if case .addIndex(let index) = op, index.table == name { return index }
            return nil
        }
        try connection.exec("SAVEPOINT rebuild_table")
        do {
            try connection.exec("DROP TABLE IF EXISTS \(SQLQuoting.identifier(temporary))")
            try connection.exec(SQLiteSchema.createTable(temporaryDeclaration))
            try connection.exec("INSERT INTO \(SQLQuoting.identifier(temporary)) (\(list)) SELECT \(list) FROM \(SQLQuoting.identifier(name))")
            try connection.exec("DROP TABLE \(SQLQuoting.identifier(name))")
            try connection.exec("ALTER TABLE \(SQLQuoting.identifier(temporary)) RENAME TO \(SQLQuoting.identifier(name))")
            for trigger in SQLiteSchema.appendOnlyTriggers(declared) { try connection.exec(trigger) }
            for index in schema.indices + ladderIndices where index.table == name {
                try connection.exec(try SQLiteSchema.createIndex(index))
            }
            try connection.exec("RELEASE rebuild_table")
        } catch {
            try? connection.exec("ROLLBACK TO rebuild_table")
            try? connection.exec("RELEASE rebuild_table")
            throw error
        }
    }
}
