// PostgreSQLRowStore+Update.swift
//
// PostgreSQLRowStore update.

import Foundation
import PersistenceKit
import SubstrateTypes
@preconcurrency import PostgresNIO
import Logging

extension PostgreSQLRowStore {

    func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
        // SQL-identifier injection guard: validate the table
        // name and all value-map column names before interpolating into the UPDATE.
        try validateSQLIdentifier(table)
        for name in values.keys { try validateSQLIdentifier(name) }
        // At-rest encryption seam (Mode 2): UPDATE is a protected-text write
        // path since ssc_facts joined the protected column set (an SSC-facts
        // write is an UPDATE carrying "ssc_facts" text —
        // PERSISTENCEKIT_SPEC §5, row-crypto protected columns). The seam seals non-empty
        // protected text and stamps keyID; it is a no-op for the
        // bitmap/timestamp updates and for the expunge scrub (empty text is
        // exempt). Mirrors the SQLite backend's updateRows wiring.
        let values = try encryptedForWrite(values, table: table, config: backend.encryptionConfig)
        // Structural content/keyID invariant (FUP-D): after the seam, a
        // protected-text update on an encrypting estate must carry a keyID.
        try assertContentKeyIDInvariant(values, table: table, config: backend.encryptionConfig)
        let cols = Array(values.keys).sorted()
        let schema = await backend.schemaDeclaration
        var bindings: [TypedValue] = []
        for c in cols {
            bindings.append(Self.bindValue(schema: schema, table: table, column: c, value: values[c]!, config: backend.encryptionConfig))
        }
        var setClauses: [String] = []
        for (i, c) in cols.enumerated() {
            setClauses.append("\"\(c)\" = $\(i + 1)")
        }
        // Compile predicate with bindings starting at $\(cols.count + 1).
        // rowWhereSQL throws — predicate column names are validated
        // inside the compiler.
        var predBindings: [TypedValue] = []
        let predSQL = try Self.rowWhereSQL(
            predicate, schema: schema, table: table,
            startIndex: cols.count + 1, bindings: &predBindings)
        bindings.append(contentsOf: predBindings)
        let pk = await backend.primaryKey(for: table)
        let boundValues = bindings
        let setSQL = setClauses.joined(separator: ", ")
        let columns = await backend.columns(for: table)
        return try await withConnection { conn in
            let keyColumn = try await backend.mutationKeyColumn(for: table, connection: conn)
            // Keyless tables count RETURNING 1 rows without manufacturing observer keys.
            // Keyed updates return the read path's declared list and, when not
            // declared, the physical key, without decrypting stored values.
            var returningColumns = columns.map(\.name)
            if let keyColumn, !returningColumns.contains(keyColumn) { returningColumns.append(keyColumn) }
            let returning = keyColumn == nil ? "1" : returningColumns.map(SQLQuoting.identifier).joined(separator: ", ")
            let sql = "UPDATE \(SQLQuoting.identifier(table)) SET \(setSQL) WHERE \(predSQL) RETURNING \(returning)"
            guard let keyColumn else {
                return try await conn.executeCountingReturnedRows(
                    sql, bindings: boundValues, logger: Logger(label: "pg.row.update"))
            }
            let returned = try await conn.executeReturningUpdatedRows(
                sql, bindings: boundValues, table: table, columns: columns, keyColumn: keyColumn,
                primaryKey: pk, logger: Logger(label: "pg.row.update"))
            for change in returned.changes {
                backend.record(.row(change), transaction: txn)
            }
            return returned.count
        }
    }
}
