// PostgreSQLPool+ConnectionString.swift
//
// PostgreSQLPool `postgres://` URL parsing.

import Foundation
import PersistenceKit
@preconcurrency import PostgresNIO
import NIOPosix
import NIOSSL
import Logging

extension PostgreSQLPool {
    /// Parse a `postgres://` URL into a driver configuration, TLS mode
    /// included. Static and `package` so `PersistenceKitPostgreSQLTestSupport`
    /// opens its admin connection (CREATE / DROP DATABASE) with the same
    /// parsing and TLS policy the pool uses.
    ///
    /// User name and password are percent-decoded: a password holding `@`,
    /// `:` or `/` must be percent-encoded in the URL, and the server compares
    /// the decoded text.
    ///
    /// A refused URL throws `StorageError.invalidConfiguration` with the
    /// reason `invalid connection string: <reason>`, the same kind and shape
    /// as the Rust port (SPEC I-9a). The reason names the problem and never
    /// the input, because the URL carries the password and error text
    /// reaches logs.
    package static func parseConnectionString(_ s: String) throws -> PostgresConnection.Configuration {
        guard let url = URL(string: s) else {
            throw StorageError.invalidConfiguration(reason: "invalid connection string: not a URL")
        }
        guard url.scheme == "postgres" || url.scheme == "postgresql" else {
            throw StorageError.invalidConfiguration(
                reason: "invalid connection string: scheme is not postgres:// or postgresql://")
        }
        let host = url.host ?? "localhost"
        let port = url.port ?? 5432
        let user = url.user(percentEncoded: false) ?? "postgres"
        let password = url.password(percentEncoded: false)
        let database = url.path.trimmingCharacters(in: CharacterSet(charactersIn: "/"))
        let dsnSSLMode = Self.sslMode(from: url)
        let tls = try parseTLSMode(host: host, dsnSSLMode: dsnSSLMode)
        return PostgresConnection.Configuration(
            host: host,
            port: port,
            username: user,
            password: password,
            database: database.isEmpty ? "postgres" : database,
            tls: tls
        )
    }

    /// Extract the `sslmode=` value from a `postgres://` URL's query, if present.
    private static func sslMode(from url: URL) -> String? {
        URLComponents(url: url, resolvingAgainstBaseURL: false)?
            .queryItems?
            .first { $0.name.lowercased() == "sslmode" }?
            .value?
            .trimmingCharacters(in: .whitespaces)
    }
}
