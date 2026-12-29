// InMemoryStateActor+SchemaOperation.swift
//
// One migration operation applied to the in-memory state.

import Foundation
import PersistenceKit
import SubstrateTypes

extension InMemoryStateActor {
    func applyOperation(_ op: SchemaOperation, toVersion: Int) throws {
        switch op {
        case .createTable(let decl):
            state.tables[decl.name] = InMemoryTable(declaration: decl)
        case .dropTable(let name):
            state.tables.removeValue(forKey: name)
        case .addColumn(let table, let column):
            // The table is changed in place below (`state.tables[table]?.`), so
            // no copy of its rows is made; only the declaration is read out here.
            guard let declaration = state.tables[table]?.declaration else {
                throw StorageError.invalidQuery(detail: "addColumn: table \(table) not found")
            }
            // The fresh-DB path creates the latest schema before replaying from
            // version 0. An already-declared column is an idempotent no-op:
            // neither its declaration nor any row is changed or backfilled.
            if declaration.columns.contains(where: { $0.name == column.name }) { break }
            if !column.nullable {
                let backfill: TypedValue?
                // Timestamp is excluded so both InMemory ports agree:
                // Rust SQLite renders a Timestamp default as NULL.
                switch column.defaultValue {
                case .some(.bool), .some(.int), .some(.bitmap), .some(.float),
                     .some(.text), .some(.uuid), .some(.hlc):
                    backfill = column.defaultValue
                default:
                    backfill = nil
                }
                if let backfill {
                    state.tables[table]?.backfill(column: column.name, value: backfill)
                } else if state.tables[table]?.rows.isEmpty == false {
                    throw StorageError.migrationFailed(
                        version: toVersion,
                        reason: "addColumn: table \(table), column \(column.name) is NOT NULL with no default InMemory can backfill"
                    )
                }
            }
            state.tables[table]?.declaration = TableDeclaration(
                name: declaration.name,
                columns: declaration.columns + [column],
                primaryKey: declaration.primaryKey,
                uniqueConstraints: declaration.uniqueConstraints,
                generatedColumns: declaration.generatedColumns,
                appendOnly: declaration.appendOnly
            )
        case .dropColumn(let table, let columnName):
            guard let declaration = state.tables[table]?.declaration else {
                throw StorageError.invalidQuery(detail: "dropColumn: table \(table) not found")
            }
            state.tables[table]?.declaration = TableDeclaration(
                name: declaration.name,
                columns: declaration.columns.filter { $0.name != columnName },
                primaryKey: declaration.primaryKey,
                uniqueConstraints: declaration.uniqueConstraints,
                generatedColumns: declaration.generatedColumns,
                appendOnly: declaration.appendOnly
            )
            // Also rebuilds the index when the column is indexed: dropping an
            // indexed column leaves nothing findable through it.
            state.tables[table]?.dropStoredColumn(columnName)
        case .addIndex(let index):
            // Registers the index on its table and rebuilds the table's index
            // over the new column set. A table that does not exist is skipped,
            // as the registration after the ladder skips it. Uniqueness is not
            // enforced and a partial predicate is not applied (see
            // `InMemoryTable.indexedColumns`).
            state.tables[index.table]?.registerIndex(name: index.name, columns: index.columns)
        case .dropIndex(let name):
            // The operation carries only the name, so every table holding an
            // index of that name unregisters it. Table names are collected
            // first: the tables are changed in place below.
            for tableName in Array(state.tables.keys) {
                state.tables[tableName]?.unregisterIndex(name: name)
            }
        case .renameColumn, .custom:
            break
        case .rebuildTable:
            // The in-memory table already carries the current declaration
            // (tables are created at the latest layout on open); nothing to
            // rebuild. See `SchemaOperation.rebuildTable`.
            break
        }
    }
}
