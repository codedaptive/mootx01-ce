// StrictReadProjectionFixtures.swift
//
// The projection storage, rows and expectations
// of PostgreSQLStrictReadTests (PostgreSQLStrictReadTests.swift).

@testable import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Foundation
import NIOCore
import PersistenceKit
import PostgresNIO
import SubstrateTypes
import Testing

extension PostgreSQLStrictReadTests {
    static let byID = [OrderClause(column: Column(table: "docs", name: "id"))]

    /// The storage for one projection case, on the case's own database
    /// (`.freshPostgreSQLDatabase`), closed on every path. Unlike
    /// `withLiveStorage` it fails, rather than returning, when there is no
    /// database, which only a case without the trait can reach.
    func withProjectionStorage(
        _ body: (PostgreSQLStorage) async throws -> Void
    ) async throws {
        let cs = try #require(
            PostgreSQLTestDatabase.url,
            "no database for this case: the case lacks .freshPostgreSQLDatabase")
        let storage = PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .postgresql(connectionString: cs, poolSize: 1),
            cacheConfig: .disabled))
        do {
            try await storage.open(schema: Self.schema)
            try await body(storage)
        } catch {
            await storage.close()
            throw error
        }
        await storage.close()
    }

    /// Three `docs` rows, each with a clean 32-byte fingerprint. Static, test-owned SQL.
    func plantThreeCleanRows(on storage: PostgreSQLStorage) async throws {
        try await execute(#"""
            INSERT INTO "docs" ("id", "doc", "fp") VALUES
              ('r1', '{}'::jsonb, decode(repeat('00', 32), 'hex')),
              ('r2', '{}'::jsonb, decode(repeat('22', 32), 'hex')),
              ('r3', '{}'::jsonb, decode(repeat('11', 32), 'hex'))
            """#, on: storage)
    }

    func sortedIDs(_ rows: [StorageRow]) -> [String] {
        rows.compactMap { row -> String? in
            if case .text(let id)? = row["id"] { return id }
            return nil
        }.sorted()
    }

    /// The three-row fixture comes back whole: every row, each with exactly `keys`.
    func expectThreeRows(_ rows: [StorageRow], _ keys: Set<String>, _ label: String) {
        #expect(sortedIDs(rows) == ["r1", "r2", "r3"], "\(label): every row comes back")
        for row in rows {
            #expect(Set(row.values.keys) == keys, "\(label): exactly the expected columns are decoded")
        }
    }
}
