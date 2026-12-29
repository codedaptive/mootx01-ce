// SQLiteBackend+FetchMatchingRows.swift
//
// The backend's reads of rows matching a predicate or conflict columns.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteBackend {
    /// Collect the row keys for rows currently matching `predicate`, read
    /// before `deleteRows` deletes them so its notifications carry each
    /// row's key. The key column is the schema's first primary-key column,
    /// else a non-generated physical `row_id`; without either, skip the pre-read.
    ///
    /// Decode the identity held by the row at deletion: on a single-column
    /// key, non-empty stored TEXT derives its deterministic key (UUID text as
    /// its UUID, other text derived; D-1); otherwise accept UUID text only.
    /// A stored INTEGER on a single key declared `.int` derives its key by
    /// `RowKeyDerivation.integerRowKey(_:)`. Other storage classes and empty
    /// text have no recoverable delete key.
    /// `internal`, not `private`, so the SQLite tests can pin that agreement
    /// without an observer subscription.
    func fetchMatchingRowKeys(table: String, predicate: StoragePredicate) throws -> [RowKey] {
        let pkColumns = tableDeclarations[table]?.table.primaryKey ?? []
        guard let pkCol = try mutationKeyColumn(for: table) else { return [] }
        // compile throws — predicate column names are validated inside
        // the compiler.
        let compiled = try SQLitePredicateCompiler.compile(predicate)
        let sql = "SELECT \"\(pkCol)\" FROM \(SQLQuoting.identifier(table)) WHERE \(compiled.sql)"
        // prepareCached: the SELECT text is the same for every delete of one
        // table and predicate shape, so the connection's statement cache
        // parses it once per shape. finalize() on a cached statement resets it
        // for reuse.
        let stmt = try connection.prepareCached(sql)
        defer { stmt.finalize() }
        for (i, v) in compiled.bindings.enumerated() {
            try stmt.bind(v, at: Int32(i + 1))
        }
        var keys: [RowKey] = []
        let integerKey = hasIntegerKey(table)
        while try stmt.step() {
            let cell = MutationKeyCell(stmt: stmt, index: 0, integerKey: integerKey)
            if let key = cell.rowKey(primaryKey: pkColumns) { keys.append(key) }
        }
        return keys
    }

    /// Fetch the full column values for every row matching `predicate`.
    ///
    /// Returns one raw-key-cell-and-values entry per row, retaining shared
    /// and undecodable keys so SET can give either a post-update identity.
    /// The raw cell uses the delete identity rule when UPDATE does not write
    /// its column; RETURNING supplies it otherwise. Without a key column,
    /// skip the pre-read and return an empty array.
    ///
    /// Used by `updateRows`, only when a subscription receives the table's
    /// updates, to compute `changedColumns` (the diff between the
    /// pre-update row and the SET values — CVK-WB4). An update nobody observes
    /// skips this read. Cost for keyed tables:
    /// one `SELECT *` before the `UPDATE`. Acceptable because `updateRows` is already O(n) on
    /// the matched rows, and the pre-read avoids a conservative "stamp all SET
    /// columns" that would defeat fieldLevelLWW precision. The pre-read is on
    /// the hot actor so there is no interleaving between SELECT and UPDATE.
    func fetchMatchingRowValues(
        table: String,
        predicate: StoragePredicate
    ) throws -> [(keyCell: MutationKeyCell?, values: [String: TypedValue])] {
        try failIfDiskFullInjectedAtPreRead()
        let schema = tableDeclarations[table]?.table
        guard let pkCol = try mutationKeyColumn(for: table) else { return [] }
        let compiled = try SQLitePredicateCompiler.compile(predicate)
        let sql = "SELECT * FROM \(SQLQuoting.identifier(table)) WHERE \(compiled.sql)"
        let stmt = try connection.prepareCached(sql)
        defer { stmt.finalize() }
        for (i, v) in compiled.bindings.enumerated() {
            try stmt.bind(v, at: Int32(i + 1))
        }
        var result: [(keyCell: MutationKeyCell?, values: [String: TypedValue])] = []
        let integerKey = hasIntegerKey(table)
        while try stmt.step() {
            let colCount = stmt.columnCount()
            var row: [String: TypedValue] = [:]
            var keyCell: MutationKeyCell?
            for i in 0..<colCount {
                let name = stmt.columnName(i)
                row[name] = try readColumn(stmt: stmt, index: i, schema: schema, columnName: name, table: table)
                if Self.foldColumnName(name) == Self.foldColumnName(pkCol) {
                    keyCell = MutationKeyCell(stmt: stmt, index: i, integerKey: integerKey)
                }
            }
            result.append((keyCell: keyCell, values: row))
        }
        return result
    }

    /// Fetch a single existing row matching all `conflictColumns` from `values`.
    ///
    /// Used by `upsertRow` to compute `changedColumns` (diff between the pre-
    /// upsert row and the incoming values — CVK-WB4). Cost: one SELECT on a
    /// unique/conflict-column index before the INSERT ON CONFLICT. The SQLite
    /// actor serializes writes so there is no interleaving between this read
    /// and the subsequent upsert. When `conflictColumns` is empty or no
    /// matching values are available, returns `nil` (treat upsert as insert).
    func fetchRowByConflictColumns(
        table: String,
        values: [String: TypedValue],
        conflictColumns: [String]
    ) throws -> [String: TypedValue]? {
        guard !conflictColumns.isEmpty else { return nil }
        try failIfDiskFullInjectedAtPreRead()
        let schema = tableDeclarations[table]?.table
        // Build WHERE clause from conflict columns that have a value in `values`.
        let pairs = conflictColumns.compactMap { col -> (String, TypedValue)? in
            guard let v = values[col] else { return nil }
            return (col, v)
        }
        guard !pairs.isEmpty else { return nil }
        let whereSQL = pairs.map { "\"\($0.0)\" = ?" }.joined(separator: " AND ")
        let sql = "SELECT * FROM \(SQLQuoting.identifier(table)) WHERE \(whereSQL) LIMIT 1"
        let stmt = try connection.prepareCached(sql)
        defer { stmt.finalize() }
        for (i, pair) in pairs.enumerated() {
            try stmt.bind(pair.1, at: Int32(i + 1))
        }
        guard try stmt.step() else { return nil }
        var row: [String: TypedValue] = [:]
        let colCount = stmt.columnCount()
        for i in 0..<colCount {
            let name = stmt.columnName(i)
            row[name] = try readColumn(stmt: stmt, index: i, schema: schema, columnName: name, table: table)
        }
        return row
    }
}
