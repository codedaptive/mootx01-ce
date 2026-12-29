// SQLiteBackend+TableDeclarations.swift
//
// The backend's validation and registration of table declarations.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteBackend {
    /// Check the whole package for conflicts without changing the registry.
    /// Different kits may share an identical declaration; a differing layout
    /// under the same SQLite table name must fail before DDL or data access.
    /// The same kit publishes each committed hop's layout, then its full layout
    /// after application succeeds.
    package func validateTableDeclarations(from schema: SchemaDeclaration) throws {
        for table in schema.tables {
            if let previous = tableDeclarations[table.name], previous.kitID != schema.kitID {
                guard tableLayoutsMatch(previous.table, table) else {
                    throw StorageError.constraintViolation(
                        detail: "table \(table.name) has conflicting declarations from "
                            + "\(previous.kitID) and \(schema.kitID)"
                    )
                }
            }
        }
    }

    /// Publish a committed hop's layout, or the full prevalidated package after
    /// the ladder and declared indices succeed. Drop only this kit's entries.
    /// Add the package's indices to `declaredIndices` by name; a name already
    /// there keeps its first declaration, and an empty `indices` changes nothing.
    /// An ungated registration also records each index in
    /// `ungatedIndexDeclarations`, first wins, so rollback never undoes it.
    /// Only gated writes enable `recordTransactionUndo`: ungated openExisting
    /// registrations must not join another task's undo log. Each undo retains
    /// the written registration's identity, so it cannot overwrite a subsequent
    /// openExisting registration, including one with an identical layout.
    package func registerTableDeclarations(
        from schema: SchemaDeclaration,
        recordTransactionUndo: Bool
    ) {
        let dropped = Set(schema.migrations.flatMap(\.operations).compactMap { operation -> String? in
            if case .dropTable(let name) = operation { return name }
            return nil
        }).subtracting(schema.tables.map(\.name))
        for name in dropped.sorted() {
            guard let previous = tableDeclarations[name], previous.kitID == schema.kitID else { continue }
            if inTransaction, recordTransactionUndo {
                pendingTableRegistryChanges.append(.declaration(
                    tableName: name, previous: previous, written: nil
                ))
            }
            tableDeclarations.removeValue(forKey: name)
        }
        for table in schema.tables {
            let previous = tableDeclarations[table.name]
            if let previous, previous.kitID != schema.kitID { continue }
            let written = RegisteredTableDeclaration(kitID: schema.kitID, table: table)
            if inTransaction, recordTransactionUndo {
                pendingTableRegistryChanges.append(.declaration(
                    tableName: table.name, previous: previous, written: written
                ))
            }
            tableDeclarations[table.name] = written
        }
        if !recordTransactionUndo {
            for index in schema.indices where ungatedIndexDeclarations[index.name] == nil {
                ungatedIndexDeclarations[index.name] = index
            }
        }
        for index in schema.indices where declaredIndices[index.name] == nil {
            if inTransaction, recordTransactionUndo {
                pendingTableRegistryChanges.append(.indexDeclaration(name: index.name))
            }
            declaredIndices[index.name] = index
        }
    }

    /// Compare the complete persisted layout used by SQLite DDL and decoding.
    private func tableLayoutsMatch(_ lhs: TableDeclaration, _ rhs: TableDeclaration) -> Bool {
        guard
            lhs.name == rhs.name,
            lhs.primaryKey == rhs.primaryKey,
            lhs.uniqueConstraints == rhs.uniqueConstraints,
            lhs.generatedColumns == rhs.generatedColumns,
            lhs.appendOnly == rhs.appendOnly,
            lhs.hashable == rhs.hashable,
            lhs.columns.count == rhs.columns.count
        else { return false }

        return zip(lhs.columns, rhs.columns).allSatisfy { left, right in
            left.name == right.name
                && left.type == right.type
                && left.nullable == right.nullable
                && left.defaultValue == right.defaultValue
                && left.role == right.role
        }
    }
}
