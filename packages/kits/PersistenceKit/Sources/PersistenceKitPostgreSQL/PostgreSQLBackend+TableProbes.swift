// PostgreSQLBackend+TableProbes.swift
//
// PostgreSQLBackend table existence probes.

import Foundation
import SubstrateTypes
import PersistenceKit
@preconcurrency import PostgresNIO
import Logging

extension PostgreSQLBackend {

    /// Prefix of the internal tables (`_storagekit_meta`, `_storagekit_audit`, ...);
    /// `tableExists` refuses names that start with it, exactly as spelled.
    static let reservedTablePrefix = "_storagekit_"

    /// Whether a base table (`r`) or partitioned table (`p`) named `name` resolves
    /// on a pool connection.
    ///
    /// `to_regclass(quote_ident($1))` resolves the quoted name through the pinned
    /// search_path, as the row stores' reads do, so the match is case-sensitive and
    /// follows the same schema a read would. It yields NULL (no row) for a name that
    /// does not resolve, and the relkind check leaves out a view, index or
    /// sequence of that name. The name is bound, never interpolated. Reads no
    /// registry and writes nothing; a closed pool or a server error is thrown.
    func tableExists(_ name: String) async throws -> Bool {
        try validateSQLIdentifier(name)
        if name.hasPrefix(Self.reservedTablePrefix) {
            throw StorageError.invalidQuery(detail: "reserved table name: \(name)")
        }
        let conn = try await pool.acquire()
        do {
            let present = try await Self.isBaseTable(name, connection: conn, logger: logger)
            await pool.release(conn)
            return present
        } catch {
            await pool.release(conn)
            throw error
        }
    }

    package func hasNoTables(connection conn: PostgresConnection) async throws -> Bool {
        let rows = try await conn.executeParameterized("""
            SELECT NOT EXISTS (
                SELECT 1 FROM pg_catalog.pg_class c
                JOIN pg_catalog.pg_namespace n ON n.oid = c.relnamespace
                WHERE c.relkind IN ('r', 'p', 'f')
                  AND n.nspname = $1
            ) AS no_tables
            """, bindings: [.text(PostgreSQLStorage.estateSchemaName)], logger: logger)
        var noTables = false
        for try await row in rows {
            noTables = try row.makeRandomAccess()["no_tables"].decode(Bool.self, context: .default)
        }
        return noTables
    }

    func hasNoTables() async throws -> Bool {
        let conn = try await pool.acquire()
        do {
            let noTables = try await hasNoTables(connection: conn)
            await pool.release(conn)
            return noTables
        } catch {
            await pool.release(conn)
            throw error
        }
    }

    /// The catalog probe behind `tableExists`, `schemaLedgerVersion(for:)` and
    /// `auditTableExists`.
    static func isBaseTable(_ name: String, connection: PostgresConnection, logger: Logger) async throws -> Bool {
        let rows = try await connection.executeParameterized(
            "SELECT c.relkind::text AS relkind FROM pg_class c WHERE c.oid = to_regclass(quote_ident($1))",
            bindings: [.text(name)], logger: logger)
        var present = false
        for try await row in rows {
            let kind = try row.makeRandomAccess()["relkind"].decode(String.self, context: .default)
            if kind == "r" || kind == "p" { present = true }
        }
        return present
    }
}
