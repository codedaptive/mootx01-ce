// PostgreSQLTestDatabase+AdminConnection.swift

import PersistenceKitPostgreSQL
import Darwin
import Foundation
import Logging
import PersistenceKit
@preconcurrency import PostgresNIO
import Testing

extension PostgreSQLTestDatabase {
    /// Create a uniquely named database on the server `base` names and
    /// return its URL. 64 random bits keep parallel tests apart.
    public static func create(base: String) async throws -> (name: String, url: String) {
        await PostgreSQLTestDatabaseDropper.shared.sweepOnFirstCreate(base: base)
        let name = "moot_test_\(getpid())_" + String(format: "%016llx", UInt64.random(in: .min ... .max))
        try await withAdminConnection(base) { connection, logger in
            // CREATE DATABASE cannot take a bind parameter; the name is
            // generated from a fixed prefix, the decimal pid and hex digits,
            // never from input.
            _ = try await connection.query(PostgresQuery(unsafeSQL: "CREATE DATABASE \"\(name)\""), logger: logger)
        }
        return (name, try replacingDatabase(in: base, with: name))
    }

    /// Await a best-effort DROP of `name` on its own admin connection.
    /// `WITH (FORCE)` ends any connection a test left open. Failures are
    /// printed with their underlying cause and do not throw.
    public static func drop(name: String, base: String) async {
        do {
            try await withAdminConnection(base) { connection, logger in
                _ = try await connection.query(
                    PostgresQuery(unsafeSQL: "DROP DATABASE IF EXISTS \"\(name)\" WITH (FORCE)"), logger: logger)
            }
        } catch {
            print("PostgreSQLTestDatabase: could not drop \(name): \(String(reflecting: error))")
        }
    }

    /// `url` with its path set to `/<database>`; every other part, the
    /// percent-encoded credentials and the query string included, is kept.
    /// A URL it cannot rewrite throws `invalidURL` with a reason only, never
    /// the URL, which carries the password.
    public static func replacingDatabase(in url: String, with database: String) throws -> String {
        guard var components = URLComponents(string: url) else {
            throw PostgreSQLTestDatabaseError.invalidURL(reason: "not a URL")
        }
        components.path = "/" + database
        guard let result = components.string else {
            throw PostgreSQLTestDatabaseError.invalidURL(reason: "the database name could not be set")
        }
        return result
    }

    /// Run `body` on a direct driver connection to `url` (no pool, so no
    /// estate schema is created or pinned on it) and close it on every path.
    /// `package`: it hands out the driver's connection type, which a test in
    /// another package must not need (ruling R-26); those use `create`,
    /// `drop`, `strings` and the trait.
    package static func withAdminConnection<T: Sendable>(
        _ url: String,
        _ body: (PostgresConnection, Logger) async throws -> T
    ) async throws -> T {
        let logger = Logger(label: "persistencekit.postgres.testdatabase")
        let connection = try await PostgresConnection.connect(
            configuration: try PostgreSQLPool.parseConnectionString(url),
            id: Int.random(in: 0..<Int.max),
            logger: logger)
        do {
            let result = try await body(connection, logger)
            try await connection.close()
            return result
        } catch {
            try? await connection.close()
            throw error
        }
    }

    /// Run a group of statements through one admin connection. The supplied
    /// reader returns each result's first column as text; DDL returns no rows.
    /// The connection closes on success and error, and never leaves this scope.
    package static func withStatements<T: Sendable>(
        in url: String,
        _ body: (_ strings: (String) async throws -> [String]) async throws -> T
    ) async throws -> T {
        try await withAdminConnection(url) { connection, logger in
            try await body { sql in
                var values: [String] = []
                for try await row in try await connection.query(PostgresQuery(unsafeSQL: sql), logger: logger) {
                    values.append(try row.decode(String.self))
                }
                return values
            }
        }
    }

    /// The first column of every row `sql` returns from the database `url`
    /// names, read as text. For assertions on the catalog.
    public static func strings(_ sql: String, in url: String) async throws -> [String] {
        try await withAdminConnection(url) { connection, logger in
            var values: [String] = []
            for try await row in try await connection.query(PostgresQuery(unsafeSQL: sql), logger: logger) {
                values.append(try row.decode(String.self))
            }
            return values
        }
    }
}
