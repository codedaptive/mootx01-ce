// PostgreSQLTimestampExactTests.swift
//
// A timestamp read from PostgreSQL is bit-identical to the `Date` the
// timestamp codec gives the same millisecond (PERSISTENCEKIT_SPEC I-3), so a
// value written through PostgreSQL reads back equal to the same value
// through SQLite (which reads the codec's text) and InMemory (which keeps the
// written `Date`; equal for every instant already on a codec millisecond).
// Both read paths are covered: the row reader (`decodeCell`, through
// `rowStore.query`) and the strict inventory-snapshot reader
// (`strictSnapshotValue`, through `captureInventorySnapshot`).
//
// The cases cover the clamp bounds (0001-01-01 and 9999-12-31T23:59:59.999),
// pre-1970 instants on both sides of a second boundary, leap days, single
// millisecond fractions, sub-millisecond input the writer rounds, values
// beyond the clamp, and a deterministic sweep across the whole range, which
// reaches the instants (most outside about 2018 to 2027) where a `Date` built
// from Double microseconds differs from the codec's in the last bit.
// Microsecond values written by SQL read back floored to the millisecond, as
// the text codec floors fraction digits.
//
// The live cases run on POSTGRES_TEST_URL; when it is absent each is a
// recorded skip, or a failure when POSTGRES_TEST_REQUIRED is exactly 1.

@testable import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Foundation
import NIOCore
import PersistenceKit
import Testing

@Suite("PostgreSQL timestamp read is the codec's Date, bit for bit", .serialized)
struct PostgreSQLTimestampExactTests {

    /// The named instants, as codec text so the list reads as the dates it pins.
    private static let named: [String] = [
        "0001-01-01T00:00:00.000Z",
        "0001-01-01T00:00:00.001Z",
        "0004-02-29T23:59:59.999Z",
        "1582-10-04T12:00:00.500Z",
        "1582-10-15T00:00:00.000Z",
        "1600-02-29T12:00:00.500Z",
        "1700-03-01T00:00:00.001Z",
        "1900-01-01T00:00:00.123Z",
        "1904-02-29T06:07:08.009Z",
        "1969-12-31T23:59:59.001Z",
        "1969-12-31T23:59:59.999Z",
        "1970-01-01T00:00:00.000Z",
        "1970-01-01T00:00:00.001Z",
        "2000-02-29T00:00:00.000Z",
        "2001-01-01T00:00:00.000Z",
        "2024-02-29T23:59:59.999Z",
        "2100-02-28T23:59:59.999Z",
        "2400-02-29T06:07:08.009Z",
        "5432-07-08T09:10:11.012Z",
        "9999-12-31T23:59:59.999Z",
    ]

    /// 0001-01-01T00:00:00.000Z and 9999-12-31T23:59:59.999Z in epoch milliseconds.
    private static let minMillis: Int64 = -62_135_596_800_000
    private static let maxMillis: Int64 = 253_402_300_799_999

    /// The codec's `Date` for a millisecond, built through its text (what
    /// SQLite reads back), and checked to be that exact millisecond.
    private static func codecDate(millis: Int64) throws -> Date {
        let date = try #require(ISO8601.date(from: ISO8601.string(from: ISO8601.date(epochMilliseconds: millis))))
        #expect(ISO8601.epochMilliseconds(from: date) == millis)
        return date
    }

    /// Every written `Date`. The named instants and the sweep are codec
    /// dates; the last four are not on a millisecond or are beyond the clamp,
    /// so the writer rounds or clamps them.
    private static func cases() throws -> [Date] {
        var out = try named.map { try #require(ISO8601.date(from: $0)) }
        // A 64-bit LCG, so a failure names the same instant on every run.
        let span = UInt64(maxMillis - minMillis) + 1
        var state: UInt64 = 0x9E37_79B9_7F4A_7C15
        for _ in 0..<512 {
            state = state &* 6_364_136_223_846_793_005 &+ 1_442_695_040_888_963_407
            out.append(try codecDate(millis: minMillis + Int64((state >> 1) % span)))
        }
        out.append(Date(timeIntervalSince1970: 1_700_000_000.123_456_7))
        out.append(Date(timeIntervalSince1970: -1_234_567_890.987_654_3))
        out.append(Date(timeIntervalSince1970: 1e12))
        out.append(Date(timeIntervalSince1970: -1e12))
        return out
    }

    /// The written `Date` as SQLite reads it back: through the codec's text.
    private static func expected(_ written: Date) throws -> Date {
        try #require(ISO8601.date(from: ISO8601.string(from: written)))
    }

    /// Equal as `Date` values and in every bit of the underlying Double.
    private static func expectIdentical(_ read: TypedValue?, _ expected: Date, _ label: String) {
        guard case .timestamp(let date)? = read else {
            Issue.record("\(label): expected a timestamp, got \(String(describing: read))")
            return
        }
        #expect(
            date.timeIntervalSinceReferenceDate.bitPattern == expected.timeIntervalSinceReferenceDate.bitPattern,
            "\(label): read \(date.timeIntervalSinceReferenceDate), codec \(expected.timeIntervalSinceReferenceDate)"
        )
        #expect(ISO8601.string(from: date) == ISO8601.string(from: expected), "\(label): same codec text")
        #expect(
            ISO8601.epochMilliseconds(from: date) == ISO8601.epochMilliseconds(from: expected),
            "\(label): the read-back value writes the same millisecond again"
        )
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

    // MARK: - Unit: the reader's decode, no server

    /// The TIMESTAMPTZ decoder gives the codec's `Date` for the binary cell
    /// the writer binds, over every case.
    @Test func decodedTimestampIsTheCodecDateForEveryWrittenMillisecond() throws {
        for (i, written) in try Self.cases().enumerated() {
            let bind = PostgresTimestampMillis(written)
            var buffer = ByteBuffer()
            buffer.writeInteger(bind.microsecondsSincePostgresEpoch)
            let decoded = try PostgresTimestampCell(
                from: &buffer, type: .timestamptz, format: .binary, context: .default
            )
            let date = try decoded.date(table: "t", column: "at")
            Self.expectIdentical(.timestamp(date), try Self.expected(written), "case \(i)")
        }
    }

    /// Sub-millisecond microseconds floor, before and after 2000-01-01, and
    /// PostgreSQL's ±infinity (Int64.max and Int64.min microseconds) decode
    /// without trapping; the read then refuses them
    /// (`PostgreSQLTimestampRangeTests`).
    @Test func decoderFloorsMicrosecondsAndNeverTraps() throws {
        func decode(_ micros: Int64) throws -> Int64 {
            var buffer = ByteBuffer()
            buffer.writeInteger(micros)
            return try PostgresTimestampCell(from: &buffer, type: .timestamptz, format: .binary, context: .default).millis
        }
        #expect(try decode(0) == 946_684_800_000)
        #expect(try decode(999) == 946_684_800_000)
        #expect(try decode(1_000) == 946_684_800_001)
        #expect(try decode(-1) == 946_684_799_999)
        #expect(try decode(-1_000) == 946_684_799_999)
        #expect(try decode(-1_001) == 946_684_799_998)
        #expect(try decode(.max) == Int64.max / 1000 + 946_684_800_000)
        #expect(try decode(.min) == Int64.min / 1000 - 1 + 946_684_800_000)
        _ = ISO8601.string(from: ISO8601.date(epochMilliseconds: try decode(.max)))
    }

    /// A cell that is not eight bytes, or not a timestamp type, is refused.
    @Test func decoderRefusesAMalformedCell() {
        var short = ByteBuffer()
        short.writeInteger(Int32(7))
        #expect(throws: (any Error).self) {
            try PostgresTimestampCell(from: &short, type: .timestamptz, format: .binary, context: .default)
        }
        var wrongType = ByteBuffer()
        wrongType.writeInteger(Int64(7))
        #expect(throws: (any Error).self) {
            try PostgresTimestampCell(from: &wrongType, type: .int8, format: .binary, context: .default)
        }
    }

    // MARK: - Live: the row reader

    @Test(.freshPostgreSQLDatabase) func rowReadIsBitIdenticalToTheCodecAcrossTheRange() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        let storage = Self.makeStorage(url)
        let table = "timestamp_exact_items"
        try await storage.open(schema: SchemaDeclaration(kitID: "PostgreSQLTimestampExact", version: 1, tables: [
            TableDeclaration(name: table, columns: [.int("id"), .timestamp("at")], primaryKey: ["id"]),
        ]))
        let cases = try Self.cases()
        for (i, written) in cases.enumerated() {
            _ = try await storage.rowStore.insert(table: table, values: ["id": .int(Int64(i)), "at": .timestamp(written)])
        }
        let rows = try await storage.rowStore.query(table: table, where: nil)
        let byID = Dictionary(uniqueKeysWithValues: rows.compactMap { row -> (Int64, TypedValue?)? in
            guard case .int(let id)? = row["id"] else { return nil }
            return (id, row["at"])
        })
        #expect(byID.count == cases.count)
        for (i, written) in cases.enumerated() {
            let expected = try Self.expected(written)
            Self.expectIdentical(byID[Int64(i)] ?? nil, expected, "case \(i) \(ISO8601.string(from: written))")
        }
        await storage.close()
    }

    /// Microseconds written by SQL floor to the millisecond the text codec
    /// reads from the same text,, flooring to the millisecond.
    @Test(.freshPostgreSQLDatabase) func foreignMicrosecondsFloorAsTheTextCodecDoes() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        let storage = Self.makeStorage(url)
        let table = "timestamp_foreign_items"
        try await storage.open(schema: SchemaDeclaration(kitID: "PostgreSQLTimestampForeign", version: 1, tables: [
            TableDeclaration(name: table, columns: [.int("id"), .timestamp("at")], primaryKey: ["id"]),
        ]))
        let texts = [
            "2024-02-29T12:34:56.789999Z",
            "2024-02-29T12:34:56.789001Z",
            "1969-12-31T23:59:59.999999Z",
            "1969-12-31T23:59:59.000001Z",
            "0001-01-01T00:00:00.000999Z",
            "9999-12-31T23:59:59.999999Z",
        ]
        for (i, text) in texts.enumerated() {
            try await Self.executeFixtureSQL(
                "INSERT INTO \"\(table)\" (\"id\", \"at\") VALUES (\(i), '\(text)'::timestamptz)", storage: storage
            )
        }
        let rows = try await storage.rowStore.query(table: table, where: nil)
        #expect(rows.count == texts.count)
        for row in rows {
            guard case .int(let id)? = row["id"], texts.indices.contains(Int(id)) else {
                Issue.record("id did not read back as a written id: \(String(describing: row["id"]))")
                continue
            }
            let text = texts[Int(id)]
            Self.expectIdentical(row["at"], try #require(ISO8601.date(from: text)), text)
        }
        await storage.close()
    }

    // MARK: - Live: the strict inventory-snapshot reader, on the two tables it captures

    @Test(.freshPostgreSQLDatabase) func snapshotReadIsBitIdenticalToTheCodec() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        let storage = Self.makeStorage(url)
        try await storage.open(schema: SchemaDeclaration(kitID: "PostgreSQLTimestampSnapshot", version: 1, tables: [
            TableDeclaration(
                name: "drawers", columns: [.int("id"), .timestamp("at")], primaryKey: ["id"]
            ),
            TableDeclaration(name: "nodes", columns: [.int("id")], primaryKey: ["id"]),
        ]))
        // A slice of the sweep keeps the snapshot well inside its row limit.
        let cases = Array(try Self.cases().prefix(64))
        for (i, written) in cases.enumerated() {
            _ = try await storage.rowStore.insert(
                table: "drawers", values: ["id": .int(Int64(i)), "at": .timestamp(written)]
            )
        }
        let snapshot = try await storage.captureInventorySnapshot()
        #expect(snapshot.drawers.count == cases.count)
        for row in snapshot.drawers {
            guard case .int(let id)? = row["id"] else { Issue.record("id did not read back"); continue }
            let written = cases[Int(id)]
            Self.expectIdentical(row["at"], try Self.expected(written), "snapshot case \(id)")
        }
        await storage.close()
    }
}
