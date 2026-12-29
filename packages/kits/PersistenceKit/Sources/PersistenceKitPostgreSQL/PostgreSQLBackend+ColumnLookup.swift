// PostgreSQLBackend+ColumnLookup.swift
//
// PostgreSQLBackend schema column and key lookup.

import Foundation
import SubstrateTypes
import PersistenceKit
@preconcurrency import PostgresNIO
import Logging

extension PostgreSQLBackend {

    // Schema column lookup. Generated columns are included so query
    // SELECT lists and row decoding surface them like any other column.
    func columns(for table: String) -> [ColumnDeclaration] {
        guard let t = schemaDeclaration?.tables.first(where: { $0.name == table }) else { return [] }
        return t.columns + t.generatedColumns.map {
            ColumnDeclaration(name: $0.name, type: $0.type, nullable: true)
        }
    }

    /// The names a projected read of `table` may name (its declared and
    /// generated columns), or nil when no declaration carries `table`.
    /// `columns(for:)` answers `[]` for both an undeclared table and a
    /// declaration with no columns; a projected read needs the two told apart,
    /// because an undeclared table has nothing to refuse a name against.
    func projectableColumnNames(for table: String) -> Set<String>? {
        schemaDeclaration?.tables.first(where: { $0.name == table })?.projectableColumnNames
    }

    func primaryKey(for table: String) -> [String] {
        schemaDeclaration?.tables.first(where: { $0.name == table })?.primaryKey ?? []
    }

    /// Resolve a mutation's returning key from its first declared primary-key
    /// column, else a non-generated `row_id`. A declared regular `row_id` needs
    /// no probe; otherwise inspect the physical table on the statement's own
    /// connection, including its transaction state. Results are not cached, so
    /// each statement sees DDL. The quoted table name follows the write's
    /// search_path, and a missing relation reads as absent without aborting a block.
    func mutationKeyColumn(for table: String, connection: PostgresConnection) async throws -> String? {
        let declaration = schemaDeclaration?.tables.first(where: { $0.name == table })
        if let primaryKey = declaration?.primaryKey.first { return primaryKey }
        if declaration?.columns.contains(where: { $0.name == "row_id" }) == true { return "row_id" }

        let sql = "SELECT EXISTS (SELECT 1 FROM pg_attribute WHERE attrelid = to_regclass($1) AND attname = 'row_id' AND attnum > 0 AND NOT attisdropped AND attgenerated = '')"
        var hasRowID = false
        // The mapped sequence drains the probe before the write and marks a
        // server failure through the same B-2c path as any other statement.
        for try await row in try await connection.executeParameterized(
            sql, bindings: [.text(SQLQuoting.identifier(table))], logger: Logger(label: "pg.row.key")) {
            if case .bool(let exists) = try decodeCell(
                row.makeRandomAccess()["exists"], type: .bool, table: table, column: "row_id") {
                hasRowID = exists
            }
        }
        return hasRowID ? "row_id" : nil
    }
}
