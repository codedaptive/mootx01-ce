// PostgreSQLStrictReadTests+Projection.swift
//
// PostgreSQLStrictReadTests: the live projected reads
// (PostgreSQLStrictReadTests.swift holds the suite and its traits).

@testable import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Foundation
import NIOCore
import PersistenceKit
import PostgresNIO
import SubstrateTypes
import Testing

// MARK: - Live projected reads (S-170, S-171)

// The contract (PERSISTENCEKIT_SPEC I-3b, S-170): a projected read selects and
// decodes only the named columns, as SQLite and Rust PostgreSQL do. An
// undecodable value in an unselected column neither aborts a strict projected
// read nor makes the lenient scan skip and count the row. The same cell, selected,
// fails the strict read and is skipped and counted by the lenient scan. An empty
// list is a full read, as `nil` is (S-171).
//
// Each case runs through the real store entry, on the storage's own row store and
// on the row store a transaction block receives. The gate is every live case's
// (R-259 item 4, S-168, `PostgreSQLTestDatabase.decision`).

extension PostgreSQLStrictReadTests {

    // MARK: Storage's own row store

    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func liveProjectionStrictReadNeverDecodesAnUnselectedCell() async throws {
        try await withProjectionStorage { storage in
            try await plantThreeRowsOneUnreadable(on: storage)
            let rows = try await storage.rowStore.query(
                table: "docs", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                columns: ["id", "doc"])
            expectThreeRows(rows, ["id", "doc"], "liveProjectionStrictRead")
        }
    }

    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func liveProjectionLenientScanNeverDecodesAnUnselectedCell() async throws {
        try await withProjectionStorage { storage in
            try await plantThreeRowsOneUnreadable(on: storage)
            let result = try await storage.rowStore.querySkipCorrupt(
                table: "docs", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                columns: ["id", "doc"])
            #expect(result.skipped == 0, "no row is counted for a cell the projection does not read")
            expectThreeRows(result.rows, ["id", "doc"], "liveProjectionLenientScan")
        }
    }

    /// Ordering can use an unselected column without adding it to returned rows.
    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func liveProjectionOrdersByAnUnselectedColumnInStrictAndLenientReads() async throws {
        try await withProjectionStorage { storage in
            try await plantThreeCleanRows(on: storage)
            // Fingerprint order is r1, r3, r2, distinct from ID and insertion order.
            let byFingerprint = [OrderClause(
                column: Column(table: "docs", name: "fp"), direction: .ascending)]
            let strict = try await storage.rowStore.query(
                table: "docs", where: nil, orderBy: byFingerprint, limit: nil, offset: nil,
                columns: ["id"])
            #expect(strict.map { $0["id"] } == [.text("r1"), .text("r3"), .text("r2")],
                    "strict projected rows retain the unselected fingerprint's order")
            for row in strict {
                #expect(Set(row.values.keys) == ["id"], "strict read returns only the selected column")
            }

            let lenient = try await storage.rowStore.querySkipCorrupt(
                table: "docs", where: nil, orderBy: byFingerprint, limit: nil, offset: nil,
                columns: ["id"])
            #expect(lenient.skipped == 0)
            #expect(lenient.rows.map { $0["id"] } == [.text("r1"), .text("r3"), .text("r2")],
                    "lenient projected rows retain the unselected fingerprint's order")
            for row in lenient.rows {
                #expect(Set(row.values.keys) == ["id"], "lenient read returns only the selected column")
            }
        }
    }

    /// The control: the same unreadable cell, selected, raises on the strict read
    /// and is skipped and counted by the lenient scan.
    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func liveProjectionSelectedCorruptCellRaisesOrIsCounted() async throws {
        try await withProjectionStorage { storage in
            try await plantThreeRowsOneUnreadable(on: storage)
            do {
                let rows = try await storage.rowStore.query(
                    table: "docs", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                    columns: ["id", "fp"])
                Issue.record("a selected 2-byte fingerprint must raise, read \(rows)")
            } catch StorageError.corruptStoredValue(let table, let column, let text) {
                #expect(table == "docs")
                #expect(column == "fp")
                #expect(text == "postgres read failed: fingerprint is 2 bytes, not 32")
            }
            let result = try await storage.rowStore.querySkipCorrupt(
                table: "docs", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                columns: ["id", "fp"])
            expectTwoReadableOneSkipped(result, "liveProjectionSelectedCorruptCell")
        }
    }

    // MARK: Row store of a transaction block

    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func liveProjectionStrictReadInATransactionNeverDecodesAnUnselectedCell() async throws {
        try await withProjectionStorage { storage in
            try await plantThreeRowsOneUnreadable(on: storage)
            let rows = try await storage.transaction(isolation: .readCommitted) { txn in
                try await txn.rowStore.query(
                    table: "docs", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                    columns: ["id", "doc"])
            }
            expectThreeRows(rows, ["id", "doc"], "liveProjectionStrictReadInATransaction")
        }
    }

    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func liveProjectionLenientScanInATransactionNeverDecodesAnUnselectedCell() async throws {
        try await withProjectionStorage { storage in
            try await plantThreeRowsOneUnreadable(on: storage)
            let result = try await storage.transaction(isolation: .readCommitted) { txn in
                try await txn.rowStore.querySkipCorrupt(
                    table: "docs", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                    columns: ["id", "doc"])
            }
            #expect(result.skipped == 0, "no row is counted for a cell the projection does not read")
            expectThreeRows(result.rows, ["id", "doc"], "liveProjectionLenientScanInATransaction")
        }
    }

    /// The control, inside a block: the selected unreadable cell raises on the
    /// strict read (the block rolls back and rethrows) and is counted by the lenient scan.
    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func liveProjectionSelectedCorruptCellInATransactionRaisesOrIsCounted() async throws {
        try await withProjectionStorage { storage in
            try await plantThreeRowsOneUnreadable(on: storage)
            do {
                let rows = try await storage.transaction(isolation: .readCommitted) { txn in
                    try await txn.rowStore.query(
                        table: "docs", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                        columns: ["id", "fp"])
                }
                Issue.record("a selected 2-byte fingerprint must raise inside a block, read \(rows)")
            } catch StorageError.corruptStoredValue(let table, let column, let text) {
                #expect(table == "docs")
                #expect(column == "fp")
                #expect(text == "postgres read failed: fingerprint is 2 bytes, not 32")
            }
            let result = try await storage.transaction(isolation: .readCommitted) { txn in
                try await txn.rowStore.querySkipCorrupt(
                    table: "docs", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                    columns: ["id", "fp"])
            }
            expectTwoReadableOneSkipped(result, "liveProjectionSelectedCorruptCellInATransaction")
        }
    }

    // MARK: Empty projection list

    /// `columns: []` is a full read on a clean table, strict and lenient, with
    /// every declared key present.
    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func liveEmptyProjectionIsAFullReadOnACleanTable() async throws {
        try await withProjectionStorage { storage in
            try await plantThreeCleanRows(on: storage)
            let strict = try await storage.rowStore.query(
                table: "docs", where: nil, orderBy: Self.byID, limit: nil, offset: nil, columns: [])
            expectThreeRows(strict, ["id", "doc", "fp"], "liveEmptyProjectionStrict")
            let lenient = try await storage.rowStore.querySkipCorrupt(
                table: "docs", where: nil, orderBy: Self.byID, limit: nil, offset: nil, columns: [])
            #expect(lenient.skipped == 0)
            expectThreeRows(lenient.rows, ["id", "doc", "fp"], "liveEmptyProjectionLenient")
        }
    }

    // MARK: Projection edge cases

    /// A projection naming a column the table declaration does not declare is
    /// refused before any SELECT is issued: the whole read throws
    /// `undeclaredColumn` and returns no row (S-190). The rows are in the table,
    /// so the refusal is the only thing that stops the read.
    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func liveProjectionNamingAnUndeclaredColumnIsRefused() async throws {
        try await withProjectionStorage { storage in
            try await plantThreeCleanRows(on: storage)
            await #expect(throws: StorageError.undeclaredColumn(table: "docs", column: "not_a_declared_column")) {
                _ = try await storage.rowStore.query(
                    table: "docs", where: nil, orderBy: Self.byID, limit: nil, offset: nil,
                    columns: ["not_a_declared_column"])
            }
        }
    }

    /// On a row-encryption estate a projection that names a protected column
    /// but not `keyID` still decrypts the value: the SELECT carries `keyID` for
    /// the decrypt and the returned row does not.
    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func liveProjectionOfAProtectedColumnWithoutKeyIDDecryptsAndOmitsKeyID() async throws {
        let cs = try #require(PostgreSQLTestDatabase.url, "no database for this case")
        // `estate_preferences.value` is a protected column (the rowCrypto map)
        // and this declaration carries `keyID`, the two conditions for sealing.
        let schema = SchemaDeclaration(
            kitID: "PostgreSQLStrictReadTestsEncrypted",
            version: 1,
            tables: [
                TableDeclaration(name: "estate_preferences",
                    columns: [.text("key"), .blob("value", nullable: true), .text("keyID", nullable: true)],
                    primaryKey: ["key"]),
            ])
        let storage = PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .postgresql(connectionString: cs, poolSize: 1),
            encryptionConfig: EstateEncryptionConfig(.rowEncryption),
            cacheConfig: .disabled))
        do {
            try await storage.open(schema: schema)
            try await storage.rowStore.insert(
                table: "estate_preferences",
                values: ["key": .text("k1"), "value": .text("secret-value")])
            let rows = try await storage.rowStore.query(
                table: "estate_preferences", where: nil, orderBy: [], limit: nil, offset: nil,
                columns: ["key", "value"])
            #expect(rows.count == 1)
            let row = try #require(rows.first)
            #expect(row["value"] == .text("secret-value"), "the sealed value is decrypted")
            #expect(Set(row.values.keys) == ["key", "value"], "keyID rode along for the decrypt and is not in the row")
        } catch {
            await storage.close()
            throw error
        }
        await storage.close()
    }
}
