// PostgreSQLStorageParityTests.swift
//
// STORAGE-PARITY-SMALL on PostgreSQL (PERSISTENCEKIT_SPEC I-3, B-4, error
// table).
//
// - The timestamp bind is the shared writer's clamped millisecond
//   (`ISO8601.epochMilliseconds(from:)`) as exact integer microseconds.
// - A unique violation is `duplicateKey` and the append-only trigger is
//   `appendOnlyViolation`, keyed on SQLSTATE.
// - A negative limit means no limit.
//
// The unit cases run without a server. The live cases run on
// POSTGRES_TEST_URL; when it is absent each is a recorded skip, or a failure
// when POSTGRES_TEST_REQUIRED is exactly 1.

@testable import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Foundation
import PersistenceKit
import Testing

@Suite("PostgreSQL storage parity: timestamp writer, duplicate key, negative limit", .serialized)
struct PostgreSQLStorageParityTests {

    private struct FixtureRow { let millis: Int64; let text: String; let label: String }

    /// The writer rows of the shared fixture
    /// Tests/Conformance/timestamp_text_edges.tsv. A reader-only row (fourth
    /// column `read`) is external text no writer prints, so it is left out.
    private static func fixtureRows() throws -> [FixtureRow] {
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .appendingPathComponent("../Conformance/timestamp_text_edges.tsv")
            .standardizedFileURL
        let text = try String(contentsOf: url, encoding: .utf8)
        return try text.split(whereSeparator: \.isNewline).compactMap { line in
            guard !line.hasPrefix("#") else { return nil }
            let f = line.split(separator: "\t").map(String.init)
            guard f.count < 4 || f[3] != "read" else { return nil }
            return FixtureRow(millis: try #require(Int64(f[0])), text: f[1], label: f[2])
        }
    }

    // MARK: - Unit: the timestamp bind

    @Test func timestampBindIsTheSharedMillisecondAsExactMicroseconds() throws {
        let rows = try Self.fixtureRows()
        #expect(rows.count == 20)
        for row in rows {
            // Built the way callers build an instant from epoch milliseconds.
            let bind = PostgresTimestampMillis(Date(timeIntervalSince1970: Double(row.millis) / 1000))
            #expect(bind.millis == row.millis, "\(row.label)")
            #expect(bind.microsecondsSincePostgresEpoch == (row.millis - 946_684_800_000) * 1000, "\(row.label)")
        }
        // A Double just under a millisecond rounds as the text writer does, so
        // .123 is never stored as .122999 (PostgresNIO's Date bind truncates).
        #expect(PostgresTimestampMillis(Date(timeIntervalSince1970: 1_700_000_000.123)).millis == 1_700_000_000_123)
    }

    @Test func timestampBindClampsAndNeverTraps() {
        let max: Int64 = 253_402_300_799_999
        let min: Int64 = -62_135_596_800_000
        #expect(PostgresTimestampMillis(Date(timeIntervalSince1970: 1e15)).millis == max)
        #expect(PostgresTimestampMillis(Date(timeIntervalSince1970: 253_402_300_800)).millis == max)
        #expect(PostgresTimestampMillis(Date(timeIntervalSince1970: -1e15)).millis == min)
        // PostgresNIO's own Date bind traps on these two.
        #expect(PostgresTimestampMillis(Date(timeIntervalSince1970: .nan)).millis == 0)
        #expect(PostgresTimestampMillis(Date(timeIntervalSince1970: 1e300)).millis == max)
    }

    // MARK: - Unit: the error map

    @Test func errorMapKeysOnSQLState() {
        guard case .duplicateKey(let table, let key)? =
            typedPostgresError(sqlState: "23505", message: "localised text", tableName: "items") else {
            Issue.record("23505 must map to duplicateKey"); return
        }
        #expect(table == "items")
        #expect(key == "(unique constraint)")
        guard case .appendOnlyViolation(let ledger)? =
            typedPostgresError(sqlState: "P0001", message: "table ledger is append-only", tableName: nil) else {
            Issue.record("the append-only trigger must map to appendOnlyViolation"); return
        }
        #expect(ledger == "ledger")
        // A raise_exception that is not our trigger has no typed variant.
        #expect(typedPostgresError(sqlState: "P0001", message: "some other raise", tableName: nil) == nil)
        #expect(typedPostgresError(sqlState: "P0001", message: "append-only rows are kept", tableName: nil) == nil)
        // Message text alone does not map: the SQLSTATE decides.
        #expect(typedPostgresError(sqlState: "42601", message: "duplicate key value", tableName: nil) == nil)
        #expect(typedPostgresError(sqlState: nil, message: "duplicate key value", tableName: nil) == nil)
    }

    @Test func storageErrorsPassThroughAndOthersWrap() {
        let ended = StorageError.transactionEnded(detail: "x")
        guard case .transactionEnded = postgresStorageError(ended, context: "c", sql: nil) else {
            Issue.record("a StorageError passes through unchanged"); return
        }
        struct Other: Error {}
        guard case .backendError(let text) = postgresStorageError(Other(), context: "PG query failed", sql: "SELECT 1") else {
            Issue.record("a non-server error is backendError"); return
        }
        #expect(text.hasPrefix("PG query failed: "))
        #expect(text.hasSuffix(" sql=SELECT 1"))
    }

    @Test(arguments: [
        ("22001", "value too long for type character varying(3): 'secret'", nil,
         .backendError(underlying: "SQLSTATE 22001 (message withheld: it can quote row values)"), "secret"),
        ("23503", "foreign key violation", nil,
         .backendError(underlying: "SQLSTATE 23503 (message withheld: it can quote row values)"), nil),
        ("22P02", nil, nil,
         .backendError(underlying: "SQLSTATE 22P02 (message withheld: it can quote row values)"), nil),
        ("42601", "syntax error at or near \"x\"", nil,
         .backendError(underlying: "syntax error at or near \"x\""), nil),
        ("23505", "duplicate key value contains 'secret'", "items",
         .duplicateKey(table: "items", key: "(unique constraint)"), nil),
        ("P0001", "table ledger is append-only", nil,
         .appendOnlyViolation(table: "ledger"), nil),
        (nil, "server message", nil, nil, nil),
        ("42601", nil, nil, nil, nil),
    ] as [(String?, String?, String?, StorageError?, String?)])
    func serverStorageErrorMapsSQLState(
        sqlState: String?, message: String?, tableName: String?, expected: StorageError?, forbidden: String?
    ) {
        let result = postgresServerStorageError(sqlState: sqlState, message: message, tableName: tableName)
        #expect(result == expected)
        if let forbidden, case .backendError(let text)? = result {
            #expect(!text.contains(forbidden))
        }
    }

    @Test(arguments: [
        ("22001", "value too long for type character varying(3): 'secret'", "SQLSTATE 22001 (message withheld: it can quote row values)"),
        ("23505", "duplicate key value violates unique constraint \"t_pkey\"", "SQLSTATE 23505 (message withheld: it can quote row values)"),
        ("3D000", "database \"estate\" does not exist", "database \"estate\" does not exist"),
        ("28P01", "password authentication failed for user \"moot\"", "password authentication failed for user \"moot\""),
        ("02000", "no data", "no data"),
        ("", "server closed", "server closed")
    ])
    func serverErrorTextWithholds22And23(sqlState: String, message: String, expected: String) {
        #expect(postgresServerErrorText(sqlState: sqlState, message: message) == expected)
    }

    // MARK: - Live

    private static let schema = SchemaDeclaration(
        kitID: "PostgreSQLStorageParityTests",
        version: 1,
        tables: [
            TableDeclaration(name: "ts_items",
                columns: [.text("label"), .timestamp("at")],
                primaryKey: ["label"]),
            TableDeclaration(name: "ledger",
                columns: [.uuid("id"), .text("note")],
                primaryKey: ["id"],
                appendOnly: true),
        ])

    private func openStorage() async throws -> PostgreSQLStorage? {
        guard let cs = PostgreSQLTestDatabase.url else { return nil }
        // The test's own database (`.freshPostgreSQLDatabase`) is the estate.
        let storage = PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .postgresql(connectionString: cs, poolSize: 1)))
        try await storage.open(schema: Self.schema)
        return storage
    }

    /// The server's own text for each stored instant, in its proleptic
    /// Gregorian calendar, formatted as the shared writer prints it.
    private func serverTexts(_ storage: PostgreSQLStorage) async throws -> [String: String] {
        let connection = try await storage.pool.acquire()
        let logger = await storage.backend.logger
        do {
            let rows = try await connection.executeParameterized(
                "SELECT label, to_char(at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') AS t FROM ts_items",
                bindings: [], logger: logger)
            var out: [String: String] = [:]
            for try await row in rows {
                let decoded = try decodeRow(row, columns: [.text("label"), .text("t")], table: "ts_items")
                if case .text(let label)? = decoded["label"], case .text(let t)? = decoded["t"] { out[label] = t }
            }
            await storage.pool.release(connection)
            return out
        } catch {
            await storage.pool.release(connection)
            throw error
        }
    }

    @Test(.freshPostgreSQLDatabase) func liveTimestampFixtureRoundTripsAndTheServerAgrees() async throws {
        guard let storage = try await openStorage() else { return }
        let rows = try Self.fixtureRows()
        for row in rows {
            _ = try await storage.rowStore.insert(table: "ts_items", values: [
                "label": .text(row.label),
                "at": .timestamp(Date(timeIntervalSince1970: Double(row.millis) / 1000)),
            ])
        }
        // Beyond the ceiling: stored clamped, as SQLite writes it.
        _ = try await storage.rowStore.insert(table: "ts_items", values: [
            "label": .text("past-9999"), "at": .timestamp(Date(timeIntervalSince1970: 1e12)),
        ])
        let read = try await storage.rowStore.query(table: "ts_items", where: nil)
        var byLabel: [String: Date] = [:]
        for r in read {
            if case .text(let l)? = r["label"], case .timestamp(let d)? = r["at"] { byLabel[l] = d }
        }
        let server = try await serverTexts(storage)
        for row in rows {
            let back = try #require(byLabel[row.label], "\(row.label)")
            #expect(ISO8601.string(from: back) == row.text, "\(row.label) read back")
            #expect(server[row.label] == row.text, "\(row.label) server text")
        }
        #expect(server["past-9999"] == "9999-12-31T23:59:59.999Z")
        await storage.close()
    }

    @Test(.freshPostgreSQLDatabase) func liveDuplicateInsertIsDuplicateKey() async throws {
        guard let storage = try await openStorage() else { return }
        let at = Date(timeIntervalSince1970: 1_700_000_000)
        _ = try await storage.rowStore.insert(table: "ts_items", values: ["label": .text("a"), "at": .timestamp(at)])
        do {
            _ = try await storage.rowStore.insert(table: "ts_items", values: ["label": .text("a"), "at": .timestamp(at)])
            Issue.record("a duplicate insert must fail")
        } catch StorageError.duplicateKey(let table, let key) {
            #expect(table == "ts_items")
            #expect(key == "(unique constraint)")
        } catch {
            Issue.record("expected duplicateKey, got \(error)")
        }
        // Inside a block, the failing statement raises duplicateKey too (B-2c).
        await #expect {
            try await storage.transaction { txn in
                _ = try await txn.rowStore.insert(table: "ts_items", values: ["label": .text("a"), "at": .timestamp(at)])
            }
        } throws: { error in
            if case StorageError.duplicateKey = error { return true }
            return false
        }
        await storage.close()
    }

    @Test(.freshPostgreSQLDatabase) func liveAppendOnlyUpdateIsAppendOnlyViolation() async throws {
        guard let storage = try await openStorage() else { return }
        let id = UUID()
        _ = try await storage.rowStore.insert(table: "ledger", values: ["id": .uuid(id), "note": .text("first")])
        do {
            _ = try await storage.rowStore.update(
                table: "ledger", values: ["note": .text("changed")],
                where: .eq(Column(table: "ledger", name: "id"), .uuid(id)))
            Issue.record("an update of an append-only table must fail")
        } catch StorageError.appendOnlyViolation(let table) {
            #expect(table == "ledger")
        } catch {
            Issue.record("expected appendOnlyViolation, got \(error)")
        }
        await storage.close()
    }

    @Test(.freshPostgreSQLDatabase) func liveNegativeLimitMeansNoLimit() async throws {
        guard let storage = try await openStorage() else { return }
        for i in 0..<3 {
            _ = try await storage.rowStore.insert(table: "ts_items", values: [
                "label": .text("r\(i)"), "at": .timestamp(Date(timeIntervalSince1970: Double(i))),
            ])
        }
        let order = [OrderClause(column: Column(table: "ts_items", name: "label"), direction: .ascending)]
        let all = try await storage.rowStore.query(table: "ts_items", where: nil, orderBy: order, limit: -1, offset: -2)
        #expect(all.count == 3)
        let two = try await storage.rowStore.query(table: "ts_items", where: nil, orderBy: order, limit: 2, offset: nil)
        #expect(two.count == 2)
        await storage.close()
    }
}
