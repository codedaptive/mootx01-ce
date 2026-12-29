// StrictReadLiveFixtures.swift
//
// The live schema, storage, fixture SQL and lenient-scan rows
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
    static let schema = SchemaDeclaration(
        kitID: "PostgreSQLStrictReadTests",
        version: 1,
        tables: [
            TableDeclaration(name: "grants",
                columns: [.text("id"), .timestamp("revoked_at", nullable: true)],
                primaryKey: ["id"]),
            TableDeclaration(name: "docs",
                columns: [.text("id"), .json("doc"), .fingerprint("fp", nullable: true)],
                primaryKey: ["id"]),
        ])

    /// Run `body` on the test's own database (`.freshPostgreSQLDatabase`) and
    /// close the storage on every path: a PostgresNIO connection dropped unclosed traps
    /// in a debug build. The trait fails or skips a case with no server before
    /// its body runs, so the URL is set here.
    func withLiveStorage(
        cache: EstateCacheConfig = .disabled,
        _ body: (PostgreSQLStorage) async throws -> Void
    ) async throws {
        guard let cs = PostgreSQLTestDatabase.url else { return }
        let storage = PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .postgresql(connectionString: cs, poolSize: 1),
            cacheConfig: cache))
        do {
            try await storage.open(schema: Self.schema)
            try await body(storage)
        } catch {
            await storage.close()
            throw error
        }
        await storage.close()
    }

    /// Run fixture SQL (static, test-owned text) on the estate's connection.
    func execute(_ sql: String, on storage: PostgreSQLStorage) async throws {
        let connection = try await storage.pool.acquire()
        let logger = await storage.backend.logger
        do {
            try await connection.executeSimple(sql, logger: logger)
            await storage.pool.release(connection)
        } catch {
            await storage.pool.release(connection)
            throw error
        }
    }

    /// Three `docs` rows, the middle one with a 2-byte fingerprint the strict
    /// reader refuses. Static, test-owned SQL.
    func plantThreeRowsOneUnreadable(on storage: PostgreSQLStorage) async throws {
        try await execute(#"""
            INSERT INTO "docs" ("id", "doc", "fp") VALUES
              ('r1', '{}'::jsonb, decode(repeat('00', 32), 'hex')),
              ('r2', '{}'::jsonb, decode('0102', 'hex')),
              ('r3', '{}'::jsonb, decode(repeat('11', 32), 'hex'))
            """#, on: storage)
    }

    func expectTwoReadableOneSkipped(_ result: (rows: [StorageRow], skipped: Int), _ label: String) {
        let ids = result.rows.compactMap { row -> String? in
            if case .text(let id)? = row["id"] { return id }
            return nil
        }.sorted()
        #expect(ids == ["r1", "r3"], "\(label): the readable rows come back")
        #expect(result.skipped == 1, "\(label): the unreadable row is counted")
        print("\(label): rows \(ids), skipped \(result.skipped)")
    }
}
