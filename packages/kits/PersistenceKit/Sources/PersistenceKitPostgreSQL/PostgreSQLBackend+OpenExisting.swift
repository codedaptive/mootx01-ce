// PostgreSQLBackend+OpenExisting.swift
//
// PostgreSQLBackend read-only schema registration.

import Foundation
import SubstrateTypes
import PersistenceKit
@preconcurrency import PostgresNIO
import Logging

extension PostgreSQLBackend {

    /// Read-only registration (`Storage.openExisting(schema:)`): no DDL and no write
    /// of any kind (no `_storagekit_meta` row, no audit row, no open lock).
    ///
    /// 1. The ledger: `schema_version:<kitID>` in `_storagekit_meta`, 0 for an
    ///    unknown kit and also when the meta table itself does not exist (a database
    ///    no kit has opened). `open` creates that table; this call must not.
    /// 2. Each declared table must be a base table and carry every declared column
    ///    at the type `typeSQL` emits for its `ColumnType`, read back as
    ///    `format_type` (`PostgreSQLSchemaEmitter.catalogTypeName`). Extra physical
    ///    columns and undeclared tables are accepted.
    /// 3. The declarations join the registry `columns(for:)` reads, through the same
    ///    `mergedDeclarations` rule `open` and `migrate` apply (SPEC I-7, "Declarations
    ///    the readers use"): a same-named table replaces, no cross-kit refusal. The
    ///    registry is an in-process value, so rolling back a transaction cannot
    ///    undo it.
    func openExistingSchema(_ schema: SchemaDeclaration, checkingLayout: Bool) async throws {
        let conn = try await pool.acquire()
        do {
            try await validateExistingSchema(schema, checkingLayout: checkingLayout, connection: conn)
            await pool.release(conn)
        } catch {
            await pool.release(conn)
            throw error
        }
        schemaDeclaration = Self.mergedDeclarations(schemaDeclaration, schema)
    }

    package func requireCurrentStorageLayout(connection conn: PostgresConnection) async throws {
        let hasMeta = try await hasEstateTable("_storagekit_meta", connection: conn)
        let layout = hasMeta ? try await readSchemaVersion(kitID: StorageLayoutLedger.kitID, connection: conn) : 0
        guard layout >= StorageLayoutLedger.version else {
            throw StorageLayoutLedger.requiresMigration(storedVersion: layout)
        }
    }

    private func validateExistingSchema(
        _ schema: SchemaDeclaration, checkingLayout: Bool, connection conn: PostgresConnection
    ) async throws {
        if checkingLayout { try await requireCurrentStorageLayout(connection: conn) }
        let hasMeta = try await hasEstateTable("_storagekit_meta", connection: conn)
        let ledger = hasMeta ? try await readSchemaVersion(kitID: schema.kitID, connection: conn) : 0
        try schema.requireFrozenVersion(ledger)
        for table in schema.tables {
            let rows = try await conn.executeParameterized("""
                SELECT a.attname::text AS name, format_type(a.atttypid, a.atttypmod) AS type
                FROM pg_attribute a JOIN pg_class c ON c.oid = a.attrelid
                WHERE a.attrelid = to_regclass(quote_ident($1)) AND c.relkind IN ('r', 'p')
                AND a.attnum > 0 AND NOT a.attisdropped
                """, bindings: [.text(table.name)], logger: logger)
            var physical: [String: String] = [:]
            for try await row in rows {
                let access = row.makeRandomAccess()
                physical[try access["name"].decode(String.self, context: .default)] =
                    try access["type"].decode(String.self, context: .default)
            }
            guard !physical.isEmpty, table.columns.allSatisfy({ column in
                physical[column.name] == PostgreSQLSchemaEmitter.catalogTypeName(column.type)
            }) else {
                throw StorageError.constraintViolation(detail: "frozen schema is incomplete: \(table.name)")
            }
        }
    }
}
