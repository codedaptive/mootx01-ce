// PostgreSQLQuoteScalarDoublingTests.swift
//
// The PostgreSQL backend doubles every quote scalar in the literals it writes
// into SQL, including a quote that a following combining mark (U+0301) joins
// into one Swift Character: a text column default and a literal predicate
// round-trip byte for byte. Live on POSTGRES_TEST_URL; each case runs on a
// database of its own. Without the URL each case is a recorded skip, or a
// failure when POSTGRES_TEST_REQUIRED is exactly 1.

import Foundation
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Testing

struct PostgreSQLQuoteScalarDoublingTests {

    /// The last three discriminate a Character-based quoter; the first three
    /// are regression vectors for the plain cases.
    static let values = [
        "it's",
        "end'",
        "a''b",
        "it'\u{301}s",
        "'\u{301}\u{302}x",
        "x'\u{301}",
    ]

    /// Run `body` on a storage for `url` and close the storage on every path:
    /// a connection dropped unclosed traps in PostgresNIO, which would hide
    /// the error the body threw.
    private func withStorage(_ url: String, _ body: (PostgreSQLStorage) async throws -> Void) async throws {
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

    @Test(.freshPostgreSQLDatabase) func textColumnDefaultIsStoredByteForByte() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await withStorage(url) { storage in
            let defaults = Self.values.enumerated().map { index, value in
                ColumnDeclaration(name: "d\(index)", type: .text, defaultValue: .text(value))
            }
            try await storage.open(schema: SchemaDeclaration(kitID: "PGQuoteDefault", version: 1, tables: [
                TableDeclaration(name: "quote_defaults", columns: [.text("id")] + defaults, primaryKey: ["id"]),
            ]))
            _ = try await storage.rowStore.insert(table: "quote_defaults", values: ["id": .text("only")])
            let row = try #require(try await storage.rowStore.query(table: "quote_defaults").first)
            for (index, value) in Self.values.enumerated() {
                guard case .text(let stored)? = row.values["d\(index)"] else {
                    Issue.record("d\(index) is not text: \(String(describing: row.values["d\(index)"]))")
                    continue
                }
                #expect(Array(stored.utf8) == Array(value.utf8), "value \(Array(value.unicodeScalars))")
            }
        }
    }

    @Test(.freshPostgreSQLDatabase) func literalPredicateSelectsTheRowHoldingEachValue() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await withStorage(url) { storage in
            try await storage.open(schema: SchemaDeclaration(kitID: "PGQuoteLiteral", version: 1, tables: [
                TableDeclaration(name: "quote_literals", columns: [.text("id"), .text("name")], primaryKey: ["id"]),
            ]))
            for (index, value) in Self.values.enumerated() {
                _ = try await storage.rowStore.insert(
                    table: "quote_literals", values: ["id": .text("r\(index)"), "name": .text(value)])
            }
            for (index, value) in Self.values.enumerated() {
                let rows = try await storage.rowStore.query(
                    table: "quote_literals",
                    where: .literal(.eq(Column(table: "quote_literals", name: "name"), .text(value))))
                #expect(rows.map { $0.values["id"] } == [.text("r\(index)")], "value \(Array(value.unicodeScalars))")
            }
        }
    }
}
