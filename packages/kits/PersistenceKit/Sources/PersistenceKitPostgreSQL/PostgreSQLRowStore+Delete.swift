// PostgreSQLRowStore+Delete.swift
//
// PostgreSQLRowStore delete.

import Foundation
import PersistenceKit
import SubstrateTypes
@preconcurrency import PostgresNIO
import Logging

extension PostgreSQLRowStore {

    func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
        // SQL-identifier injection guard: validate the table
        // name before it is interpolated into the DELETE statement. Predicate
        // column names are validated inside rowWhereSQL via the compiler.
        try validateSQLIdentifier(table)
        let schema = await backend.schemaDeclaration
        var bindings: [TypedValue] = []
        let predSQL = try Self.rowWhereSQL(
            predicate, schema: schema, table: table, startIndex: 1, bindings: &bindings)
        let pk = await backend.primaryKey(for: table)
        let columns = await backend.columns(for: table)
        let boundValues = bindings
        return try await withConnection { conn in
            let keyColumn = try await backend.mutationKeyColumn(for: table, connection: conn)
            let returning = keyColumn.map(SQLQuoting.identifier) ?? "1"
            let sql = "DELETE FROM \(SQLQuoting.identifier(table)) WHERE \(predSQL) RETURNING \(returning)"
            guard let keyColumn else {
                return try await conn.executeCountingReturnedRows(
                    sql, bindings: boundValues, logger: Logger(label: "pg.row.delete"))
            }
            let returned = try await conn.executeReturningRowKeys(
                sql, bindings: boundValues, table: table, columns: columns, keyColumn: keyColumn,
                primaryKey: pk, logger: Logger(label: "pg.row.delete"))
            for key in returned.keys {
                backend.record(.row(TableChange(table: table, event: .delete, rowKey: key)), transaction: txn)
            }
            return returned.count
        }
    }
}
