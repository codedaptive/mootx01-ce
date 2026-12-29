// PostgreSQLRowStore+Count.swift
//
// PostgreSQLRowStore count.

import Foundation
import PersistenceKit
import SubstrateTypes
@preconcurrency import PostgresNIO
import Logging

extension PostgreSQLRowStore {

    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        // SQL-identifier injection guard: validate the table
        // name before it is interpolated into the COUNT query.
        try validateSQLIdentifier(table)
        let schema = await backend.schemaDeclaration
        var sql = "SELECT COUNT(*) AS \"c\" FROM \(SQLQuoting.identifier(table))"
        var bindings: [TypedValue] = []
        if let p = predicate {
            // rowWhereSQL throws — predicate column names validated
            // inside the compiler.
            sql += " WHERE \(try Self.rowWhereSQL(p, schema: schema, table: table, startIndex: 1, bindings: &bindings))"
        }
        let _sql = sql
        let _bindings = bindings
        return try await withConnection { conn in
            let pgRows = try await conn.executeParameterized(_sql, bindings: _bindings, logger: Logger(label: "pg.row.count"))
            // A count that does not decode raises rather than reading as 0.
            for try await row in pgRows {
                return Int(try decodeCount(row.makeRandomAccess()["c"], table: table, column: "COUNT(*)"))
            }
            return 0
        }
    }
}
