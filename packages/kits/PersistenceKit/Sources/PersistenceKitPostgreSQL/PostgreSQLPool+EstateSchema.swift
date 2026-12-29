// PostgreSQLPool+EstateSchema.swift
//
// PostgreSQLPool estate schema creation, tolerant of concurrent creators.

import Foundation
import PersistenceKit
@preconcurrency import PostgresNIO
import NIOPosix
import NIOSSL
import Logging

extension PostgreSQLPool {
    /// Create the estate schema when it is absent.
    ///
    /// The schema is shared by every open of the database, so creation must
    /// handle two cases:
    /// - A role without CREATE on the database can still use an estate
    ///   someone else created. Existence is checked first and CREATE is
    ///   issued only when the schema is missing, so such a role never runs it.
    /// - Concurrent opens race on creation. `CREATE SCHEMA IF NOT EXISTS` is
    ///   not atomic against a concurrent creator: the loser can still raise
    ///   23505 (unique_violation on pg_namespace_nspname_index) or 42P06
    ///   (duplicate_schema). Either means another open created it, which is
    ///   the outcome wanted, so both are tolerated.
    static func ensureEstateSchema(_ name: String, on connection: PostgresConnection, logger: Logger) async throws {
        let existsQuery: PostgresQuery = "SELECT 1 FROM pg_namespace WHERE nspname = \(name)"
        #if DEBUG
        SQLStatementRecorder.current?.record(existsQuery.sql)
        #endif
        var exists = false
        for try await _ in try await connection.query(existsQuery, logger: logger) { exists = true }
        if exists { return }
        do {
            // The name is the fixed `PostgreSQLStorage.estateSchemaName`, never
            // input; an identifier cannot be a bind parameter. The driver's
            // `query` is used rather than `executeSimple` so the server's
            // SQLSTATE reaches the check below unmapped.
            let create = PostgresQuery(unsafeSQL: "CREATE SCHEMA IF NOT EXISTS \(SQLQuoting.identifier(name))")
            #if DEBUG
            SQLStatementRecorder.current?.record(create.sql)
            #endif
            for try await _ in try await connection.query(create, logger: logger) {}
        } catch {
            if Self.isConcurrentSchemaCreation(error) { return }
            throw error
        }
    }

    /// True when `error` is a server error whose SQLSTATE a concurrent
    /// creator of the same schema causes (`isConcurrentSchemaCreation(sqlState:)`).
    static func isConcurrentSchemaCreation(_ error: any Error) -> Bool {
        isConcurrentSchemaCreation(sqlState: (error as? PSQLError)?.serverInfo?[.sqlState])
    }

    /// True for the two SQLSTATEs a concurrent creator of the same schema
    /// causes: 23505 (unique_violation) and 42P06 (duplicate_schema). Any
    /// other code, or none, is a real failure. Split from the error form so a
    /// test can pin the classification without a server (PSQLError has no
    /// public initialiser carrying server info).
    static func isConcurrentSchemaCreation(sqlState: String?) -> Bool {
        sqlState == "23505" || sqlState == "42P06"
    }
}
