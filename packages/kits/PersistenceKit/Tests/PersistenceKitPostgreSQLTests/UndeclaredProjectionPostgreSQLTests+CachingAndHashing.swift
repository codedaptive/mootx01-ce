// UndeclaredProjectionPostgreSQLTests+CachingAndHashing.swift
//
// UndeclaredProjectionPostgreSQLTests: projected reads through CachingRowStore and
// HashingRowStore
// (UndeclaredProjectionPostgreSQLTests.swift holds the suite and its traits).

import Testing
import Foundation
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import SubstrateTypes

extension UndeclaredProjectionPostgreSQLTests {
    // MARK: - Through CachingRowStore
    /// CachingRowStore over the PostgreSQL row store forwards the refusal, strict and lenient.
    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func postgresProjectionThroughCachingRowStoreRefusesAnUndeclaredColumn() async throws {
        try await withItemsStorage { storage in
            let cached = CachingRowStore(backing: storage.rowStore, config: Self.cacheConfig)
            await #expect(throws: Self.ghost) {
                _ = try await cached.query(
                    table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                    columns: ["id", "ghost"])
            }
            await #expect(throws: Self.ghost) {
                _ = try await cached.querySkipCorrupt(
                    table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                    columns: ["id", "ghost"])
            }
        }
    }

    /// CachingRowStore over the PostgreSQL row store returns declared-only reads unchanged.
    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func postgresProjectionOfDeclaredColumnsThroughCachingRowStoreIsUnchanged() async throws {
        try await withItemsStorage { storage in
            let cached = CachingRowStore(backing: storage.rowStore, config: Self.cacheConfig)
            let rows = try await cached.query(
                table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                columns: ["id", "label"])
            #expect(rows.map(\.values) == Self.twinRows)
            let result = try await cached.querySkipCorrupt(
                table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                columns: ["id", "label"])
            #expect(result.skipped == 0)
            #expect(result.rows.map(\.values) == Self.twinRows)
        }
    }

    // MARK: - Through HashingRowStore

    /// HashingRowStore over the PostgreSQL row store forwards the refusal, strict and lenient.
    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func postgresProjectionThroughHashingRowStoreRefusesAnUndeclaredColumn() async throws {
        try await withItemsStorage { storage in
            let hashed = hashing(storage.rowStore)
            await #expect(throws: Self.ghost) {
                _ = try await hashed.query(
                    table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                    columns: ["id", "ghost"])
            }
            await #expect(throws: Self.ghost) {
                _ = try await hashed.querySkipCorrupt(
                    table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                    columns: ["id", "ghost"])
            }
        }
    }

    /// HashingRowStore over the PostgreSQL row store returns declared-only reads unchanged.
    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func postgresProjectionOfDeclaredColumnsThroughHashingRowStoreIsUnchanged() async throws {
        try await withItemsStorage { storage in
            let hashed = hashing(storage.rowStore)
            let rows = try await hashed.query(
                table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                columns: ["id", "label"])
            #expect(rows.map(\.values) == Self.twinRows)
            let result = try await hashed.querySkipCorrupt(
                table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                columns: ["id", "label"])
            #expect(result.skipped == 0)
            #expect(result.rows.map(\.values) == Self.twinRows)
        }
    }
}
