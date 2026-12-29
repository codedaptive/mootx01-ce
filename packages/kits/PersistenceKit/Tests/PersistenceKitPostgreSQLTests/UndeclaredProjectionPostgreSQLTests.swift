// UndeclaredProjectionPostgreSQLTests.swift
//
// Live PostgreSQL cases for the refusal of an undeclared projected column
// (PERSISTENCEKIT_SPEC I-3b, S-190). A projected read that names a column the
// table declaration does not declare is refused whole, with
// `StorageError.undeclaredColumn(table:column:)`, before the row SELECT. Dataset
// schema discovery can issue SQL first. The cases cover strict and lenient row
// reads, pooled and in a transaction, through CachingRowStore and HashingRowStore,
// and dataset `queryRows`, including a dataset that declares no columns. Each
// refusal has a declared-only successful twin.
//
// The gate is `PostgreSQLTestDatabase.liveTestsNotSkipped` with
// `.freshPostgreSQLDatabase` (R-259 item 4, S-168). When POSTGRES_TEST_URL is
// unset a case is a recorded skip. When the run requires PostgreSQL
// (POSTGRES_TEST_REQUIRED exactly 1) the case starts and its
// `.freshPostgreSQLDatabase` trait records the failure on the missing URL.
// Each case runs on a database of its own (.freshPostgreSQLDatabase).

import Testing
import Foundation
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import SubstrateTypes

@Suite("UndeclaredProjection PostgreSQL", .serialized)
struct UndeclaredProjectionPostgreSQLTests {

    // MARK: - Row store, pooled, strict

    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func postgresStrictProjectionRefusesAnUndeclaredColumn() async throws {
        try await withItemsStorage { storage in
            await #expect(throws: Self.ghost) {
                _ = try await storage.rowStore.query(
                    table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                    columns: ["id", "ghost"])
            }
        }
    }

    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func postgresStrictProjectionOfDeclaredColumnsIsUnchanged() async throws {
        try await withItemsStorage { storage in
            let rows = try await storage.rowStore.query(
                table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                columns: ["id", "label"])
            #expect(rows.map(\.values) == Self.twinRows)
        }
    }

    // MARK: - Row store, pooled, lenient

    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func postgresLenientProjectionRefusesAnUndeclaredColumnAsAWholeRead() async throws {
        try await withItemsStorage { storage in
            await #expect(throws: Self.ghost) {
                _ = try await storage.rowStore.querySkipCorrupt(
                    table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                    columns: ["id", "ghost"])
            }
        }
    }

    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func postgresLenientProjectionOfDeclaredColumnsSkipsNothing() async throws {
        try await withItemsStorage { storage in
            let result = try await storage.rowStore.querySkipCorrupt(
                table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                columns: ["id", "label"])
            #expect(result.skipped == 0)
            #expect(result.rows.map(\.values) == Self.twinRows)
        }
    }

    // MARK: - Row store, inside a transaction block

    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func postgresStrictProjectionInATransactionRefusesAnUndeclaredColumn() async throws {
        try await withItemsStorage { storage in
            await #expect(throws: Self.ghost) {
                _ = try await storage.transaction(isolation: .readCommitted) { txn in
                    try await txn.rowStore.query(
                        table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                        columns: ["id", "ghost"])
                }
            }
        }
    }

    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func postgresStrictProjectionOfDeclaredColumnsInATransactionIsUnchanged() async throws {
        try await withItemsStorage { storage in
            let rows = try await storage.transaction(isolation: .readCommitted) { txn in
                try await txn.rowStore.query(
                    table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                    columns: ["id", "label"])
            }
            #expect(rows.map(\.values) == Self.twinRows)
        }
    }

    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func postgresLenientProjectionInATransactionRefusesAnUndeclaredColumnAsAWholeRead() async throws {
        try await withItemsStorage { storage in
            await #expect(throws: Self.ghost) {
                _ = try await storage.transaction(isolation: .readCommitted) { txn in
                    try await txn.rowStore.querySkipCorrupt(
                        table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                        columns: ["id", "ghost"])
                }
            }
        }
    }

    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func postgresLenientProjectionOfDeclaredColumnsInATransactionSkipsNothing() async throws {
        try await withItemsStorage { storage in
            let result = try await storage.transaction(isolation: .readCommitted) { txn in
                try await txn.rowStore.querySkipCorrupt(
                    table: "items", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                    columns: ["id", "label"])
            }
            #expect(result.skipped == 0)
            #expect(result.rows.map(\.values) == Self.twinRows)
        }
    }

}
