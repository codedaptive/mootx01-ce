// PostgreSQLTimestampRangeTests.swift
//
// A TIMESTAMPTZ read from PostgreSQL is accepted only inside the codec's
// round-trip range, 0001-01-01T00:00:00.000Z to 9999-12-31T23:59:59.999Z
// after the microseconds are floored to the millisecond (PERSISTENCEKIT_SPEC
// I-3). A stored value outside it, PostgreSQL's `infinity` and `-infinity`
// included, raises `corruptStoredValue` naming the table, the column and the
// stored value; it is never clamped and never read as a far `Date`. Every
// read path refuses it the same way: the row reader (`rowStore.query`), the
// lenient scan (skipped and counted, I-3b) and the strict inventory-snapshot
// reader. The values are written by SQL, since the kit writers clamp to the
// range and cannot store them.
//
// The live cases run on POSTGRES_TEST_URL; when it is absent each is a
// recorded skip, or a failure when POSTGRES_TEST_REQUIRED is exactly 1.

@testable import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Foundation
import NIOCore
import PersistenceKit
import Testing

@Suite("PostgreSQL timestamp read refuses a value outside 0001-9999", .serialized)
struct PostgreSQLTimestampRangeTests {

    /// The refused values: the SQL that stores each, and the stored text the
    /// error carries for it. The raw value is PostgreSQL's own, microseconds
    /// since 2000-01-01T00:00:00Z, with Int64.max and Int64.min named as the
    /// server names them.
    private static let refused: [(sql: String, storedText: String)] = [
        ("'infinity'::timestamptz", text("infinity")),
        ("'-infinity'::timestamptz", text("-infinity")),
        // 10000-01-01T00:00:00Z: one millisecond past the ceiling.
        ("make_timestamptz(10000, 1, 1, 0, 0, 0, 'UTC')",
         text("252455616000000000 microseconds since 2000-01-01T00:00:00Z")),
        // One microsecond before 0001-01-01T00:00:00Z floors to the
        // millisecond before the floor.
        ("'0001-01-01T00:00:00Z'::timestamptz - interval '1 microsecond'",
         text("-63082281600000001 microseconds since 2000-01-01T00:00:00Z")),
    ]

    /// The stored text for a refused value `value`.
    private static func text(_ value: String) -> String {
        "postgres read failed: timestamp \(value) is outside 0001-01-01T00:00:00.000Z to 9999-12-31T23:59:59.999Z"
    }

    private static func makeStorage(_ url: String) -> PostgreSQLStorage {
        PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .postgresql(connectionString: url, poolSize: 1)
        ))
    }

    /// Runs static, test-owned SQL on the storage's own connection.
    private static func executeFixtureSQL(_ sql: String, storage: PostgreSQLStorage) async throws {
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

    // MARK: - Unit: the reader's range check, no server

    /// The decoded cell for a raw microsecond count, PostgreSQL's binary form.
    private static func cell(_ micros: Int64) throws -> PostgresTimestampCell {
        var buffer = ByteBuffer()
        buffer.writeInteger(micros)
        return try PostgresTimestampCell(from: &buffer, type: .timestamptz, format: .binary, context: .default)
    }

    /// The first and last accepted microseconds read as the bounds; the
    /// microsecond on either side of them, and ±infinity, are refused with
    /// the stored text the writer produces.
    @Test func rangeCheckAcceptsExactlyTheWriteClampRange() throws {
        // 0001-01-01T00:00:00Z and the last microsecond of 9999, since 2000-01-01.
        let floorMicros: Int64 = -63_082_281_600_000_000
        let ceilingMicros: Int64 = 252_455_615_999_999_999
        #expect(try Self.cell(floorMicros).date(table: "t", column: "at")
            == ISO8601.date(epochMilliseconds: ISO8601.minRoundTripMilliseconds))
        #expect(try Self.cell(ceilingMicros).date(table: "t", column: "at")
            == ISO8601.date(epochMilliseconds: ISO8601.maxRoundTripMilliseconds))
        let refused: [(Int64, String)] = [
            (floorMicros - 1, "-63082281600000001 microseconds since 2000-01-01T00:00:00Z"),
            (ceilingMicros + 1, "252455616000000000 microseconds since 2000-01-01T00:00:00Z"),
            (.max, "infinity"),
            (.min, "-infinity"),
        ]
        for (micros, value) in refused {
            #expect(throws: StorageError.corruptStoredValue(table: "t", column: "at", storedText: Self.text(value))) {
                _ = try Self.cell(micros).date(table: "t", column: "at")
            }
        }
    }

    // MARK: - Live: the row reader and the lenient scan

    /// The two bounds read back as themselves; each refused value raises
    /// `corruptStoredValue` naming the table, the column and the value, and
    /// the lenient scan skips and counts its row.
    @Test(.freshPostgreSQLDatabase) func rowReadRefusesAValueOutsideTheRange() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        let storage = Self.makeStorage(url)
        let table = "timestamp_range_items"
        try await storage.open(schema: SchemaDeclaration(kitID: "PostgreSQLTimestampRange", version: 1, tables: [
            TableDeclaration(name: table, columns: [.int("id"), .timestamp("at")], primaryKey: ["id"]),
        ]))

        // The bounds: the floor, and the last microsecond of 9999, which
        // floors to the ceiling millisecond.
        try await Self.executeFixtureSQL(
            "INSERT INTO \"\(table)\" (\"id\", \"at\") VALUES "
                + "(0, '0001-01-01T00:00:00Z'::timestamptz), (1, '9999-12-31T23:59:59.999999Z'::timestamptz)",
            storage: storage
        )
        let bounds = try await storage.rowStore.query(table: table, where: nil)
        let byID = Dictionary(uniqueKeysWithValues: bounds.compactMap { row -> (Int64, TypedValue?)? in
            guard case .int(let id)? = row["id"] else { return nil }
            return (id, row["at"])
        })
        #expect(byID[0] == .timestamp(ISO8601.date(epochMilliseconds: -62_135_596_800_000)), "the floor reads")
        #expect(byID[1] == .timestamp(ISO8601.date(epochMilliseconds: 253_402_300_799_999)), "the ceiling reads")
        try await Self.executeFixtureSQL("DELETE FROM \"\(table)\"", storage: storage)

        for (sql, storedText) in Self.refused {
            try await Self.executeFixtureSQL(
                "INSERT INTO \"\(table)\" (\"id\", \"at\") VALUES (7, \(sql))", storage: storage
            )
            await #expect(
                throws: StorageError.corruptStoredValue(table: table, column: "at", storedText: storedText),
                "\(sql): the row read refuses it"
            ) {
                _ = try await storage.rowStore.query(table: table, where: nil)
            }
            let scan = try await storage.rowStore.querySkipCorrupt(
                table: table, where: nil, orderBy: [], limit: nil, offset: nil, columns: nil
            )
            #expect(scan.rows.isEmpty && scan.skipped == 1, "\(sql): the lenient scan skips the row")
            try await Self.executeFixtureSQL("DELETE FROM \"\(table)\"", storage: storage)
        }
        await storage.close()
    }

    // MARK: - Live: the strict inventory-snapshot reader

    /// The snapshot raises the same `corruptStoredValue` as the row reader.
    @Test(.freshPostgreSQLDatabase) func snapshotRefusesAValueOutsideTheRange() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        let storage = Self.makeStorage(url)
        try await storage.open(schema: SchemaDeclaration(kitID: "PostgreSQLTimestampRangeSnapshot", version: 1, tables: [
            TableDeclaration(name: "drawers", columns: [.int("id"), .timestamp("at")], primaryKey: ["id"]),
            TableDeclaration(name: "nodes", columns: [.int("id")], primaryKey: ["id"]),
        ]))
        for (sql, storedText) in Self.refused {
            try await Self.executeFixtureSQL(
                "INSERT INTO \"drawers\" (\"id\", \"at\") VALUES (7, \(sql))", storage: storage
            )
            await #expect(
                throws: StorageError.corruptStoredValue(table: "drawers", column: "at", storedText: storedText),
                "\(sql): the snapshot refuses it"
            ) {
                _ = try await storage.captureInventorySnapshot()
            }
            try await Self.executeFixtureSQL("DELETE FROM \"drawers\"", storage: storage)
        }
        await storage.close()
    }
}
