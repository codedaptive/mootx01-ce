// SQLiteBackend+UnobservedUpdate.swift
//
// The backend's update of a table nobody observes for updates.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteBackend {
    /// Whether any subscription would receive an update of `table` now: one
    /// naming the table with the `update` event, or an all-tables one.
    func updateIsObserved(table: String) -> Bool {
        guard let observerRegistry else { return false }
        return !observerRegistry.updateReceivers(table: table).isEmpty
    }

    /// Run `UPDATE ... RETURNING <key column>` without the pre-read, the full
    /// row or the generated-column probe, and return the count of rows
    /// returned. The returned keys are kept with the write's pending changes,
    /// so a subscriber that registers before the write commits still gets a
    /// key-only change per row whose key cell names a key. A table with no
    /// key column runs a plain `UPDATE`, keeps no keys, and returns
    /// `sqlite3_changes`.
    func updateRowsUnobserved(
        table: String, values: [String: TypedValue], where predicate: StoragePredicate
    ) throws -> Int {
        let keyColumn = try mutationKeyColumn(for: table)
        let assignments = values.sorted { $0.key < $1.key }
        let setClause = assignments.map { "\"\($0.key)\" = ?" }.joined(separator: ", ")
        let compiled = try SQLitePredicateCompiler.compile(predicate)
        var sql = "UPDATE \(SQLQuoting.identifier(table)) SET \(setClause) WHERE \(compiled.sql)"
        if let keyColumn { sql += " RETURNING \(SQLQuoting.identifier(keyColumn))" }
        let stmt = try connection.prepareCached(sql)
        defer { stmt.finalize() }
        var idx: Int32 = 1
        for assignment in assignments {
            try stmt.bind(assignment.value, at: idx); idx += 1
        }
        for v in compiled.bindings {
            try stmt.bind(v, at: idx); idx += 1
        }
        guard keyColumn != nil else {
            _ = try stmt.step()
            return Int(sqlite3_changes(connection.handle))
        }
        let integerKey = hasIntegerKey(table)
        let primaryKey = tableDeclarations[table]?.table.primaryKey ?? []
        var count = 0
        var keys: [RowKey] = []
        while try stmt.step() {
            count += 1
            let cell = MutationKeyCell(stmt: stmt, index: 0, integerKey: integerKey)
            if let key = cell.rowKey(primaryKey: primaryKey) { keys.append(key) }
        }
        if !keys.isEmpty { notifyUpdatedKeys(table: table, keys: keys) }
        return count
    }
}
