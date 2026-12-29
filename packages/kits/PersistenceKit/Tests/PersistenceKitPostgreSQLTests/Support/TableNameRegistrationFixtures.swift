// TableNameRegistrationFixtures.swift
//
// The storage, table declarations, catalog reads and refusal expectation of
// PostgreSQLTableNameRegistrationTests (PostgreSQLTableNameRegistrationTests.swift).

import Foundation
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Testing

extension PostgreSQLTableNameRegistrationTests {
    /// Run `body` on a storage for `url` and close the storage on every path:
    /// a connection dropped unclosed traps in PostgresNIO, which would hide
    /// the error the body threw.
    func withStorage(_ url: String, _ body: (PostgreSQLStorage) async throws -> Void) async throws {
        let storage = PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .postgresql(connectionString: url, poolSize: 2)))
        do {
            try await body(storage)
        } catch {
            await storage.close()
            throw error
        }
        await storage.close()
    }

    /// A valid one-column table.
    func table(_ name: String) -> TableDeclaration {
        TableDeclaration(name: name, columns: [.text("id")], primaryKey: ["id"])
    }

    /// Every user table in the database `url` names, as "schema.table", sorted.
    /// Read from the catalog for every schema, so a table created in any
    /// schema shows up. The database is fresh per case, so an empty list means
    /// the case created no table.
    func tables(in url: String) async throws -> [String] {
        try await PostgreSQLTestDatabase.strings("""
            SELECT table_schema::text || '.' || table_name::text
            FROM information_schema.tables
            WHERE table_schema NOT IN ('pg_catalog', 'information_schema')
            ORDER BY 1
            """, in: url)
    }

    /// Asserts that `body` throws invalidIdentifier naming `name`. The payload
    /// is compared as UTF-8 bytes, so a name the backend normalised before
    /// reporting it fails the case.
    func expectRefused(
        named name: String,
        sourceLocation: SourceLocation = #_sourceLocation,
        _ body: () async throws -> Void
    ) async {
        do {
            try await body()
            Issue.record("the call accepted the name \(Array(name.unicodeScalars))", sourceLocation: sourceLocation)
        } catch StorageError.invalidIdentifier(let reported) {
            #expect(Array(reported.utf8) == Array(name.utf8),
                    "reported \(Array(reported.unicodeScalars)), expected \(Array(name.unicodeScalars))",
                    sourceLocation: sourceLocation)
        } catch {
            Issue.record("expected invalidIdentifier(name: \(name)), got \(error)", sourceLocation: sourceLocation)
        }
    }

    /// A valid table `name` whose columns are `id` followed by `columns`, all
    /// text. Each C2 case varies one identifier and keeps the rest valid.
    func table(_ name: String, columns: [String]) -> TableDeclaration {
        TableDeclaration(
            name: name,
            columns: [ColumnDeclaration.text("id")] + columns.map { ColumnDeclaration.text($0) },
            primaryKey: ["id"])
    }

    /// The column names of t_ok in table order, across every user schema. Every
    /// C2 case that reads columns reads this one table.
    func tOkColumns(in url: String) async throws -> [String] {
        try await PostgreSQLTestDatabase.strings("""
            SELECT column_name::text
            FROM information_schema.columns
            WHERE table_schema NOT IN ('pg_catalog', 'information_schema') AND table_name = 't_ok'
            ORDER BY ordinal_position
            """, in: url)
    }
}
