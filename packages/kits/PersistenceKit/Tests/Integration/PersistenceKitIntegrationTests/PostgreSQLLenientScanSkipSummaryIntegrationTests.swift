import Foundation
@testable import PersistenceKit
@testable import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Testing

@Suite
struct PostgreSQLLenientScanSkipSummaryIntegrationTests {
    private static let schema = SchemaDeclaration(kitID: "PostgreSQLSkipSummary", version: 1, tables: [
        TableDeclaration(name: "estate_preferences", columns: [
            .int("ord"), .timestamp("filedAt"), .fingerprint("fp", nullable: true),
            .blob("value", nullable: true), .text("keyID", nullable: true),
        ], primaryKey: ["ord"]),
    ])
    private static let projection = ["ord", "filedAt", "fp", "value", "keyID"]

    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase, arguments: [
            ("skips", false, false), ("skips", true, false),
            ("skips", false, true), ("skips", true, true),
            ("clean", false, false), ("clean", true, false),
            ("clean", false, true), ("clean", true, true),
            ("failure", false, false), ("failure", true, false),
            ("failure", false, true), ("failure", true, true),
          ])
    func querySkipCorrupt(_ scenario: String, _ projected: Bool, _ transaction: Bool) async throws {
        let url = try #require(PostgreSQLTestDatabase.url)
        let storage = PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .postgresql(connectionString: url, poolSize: 1),
            encryptionConfig: scenario == "failure" ? EstateEncryptionConfig(.rowEncryption) : .plaintext,
            cacheConfig: .disabled))
        try await storage.open(schema: Self.schema)
        let capture = SkipSummaryLines()
        await storage.setSkipSummarySink { line in capture.lines.withLock { $0.append(line) } }
        do {
            try await PostgreSQLTestDatabase.withStatements(in: url) { execute in
                _ = try await execute("INSERT INTO moot.estate_preferences (ord, \"filedAt\") VALUES (0, '2026-06-12T18:02:48Z')")
                if scenario == "skips" {
                    _ = try await execute("""
                        INSERT INTO moot.estate_preferences (ord, "filedAt", fp) VALUES
                        (1, 'infinity', NULL), (2, 'infinity', NULL), (3, '-infinity', NULL),
                        (4, '2026-06-12T18:02:48Z', decode('0102', 'hex'))
                        """)
                }
                if scenario == "failure" {
                    _ = try await execute("INSERT INTO moot.estate_preferences (ord, \"filedAt\") VALUES (1, 'infinity')")
                }
            }
            if scenario == "failure" {
                _ = try await storage.rowStore.insert(table: "estate_preferences", values: [
                    "ord": .int(2), "filedAt": .timestamp(Date(timeIntervalSince1970: 0)),
                    "value": .text("sealed"),
                ])
                try await PostgreSQLTestDatabase.withStatements(in: url) { execute in
                    _ = try await execute("UPDATE moot.estate_preferences SET value = decode('00', 'hex') WHERE ord = 2")
                }
            }
            do {
                let result: (rows: [StorageRow], skipped: Int)
                if transaction {
                    result = try await storage.transaction(isolation: .readCommitted) { txn in
                        try await txn.rowStore.querySkipCorrupt(
                            table: "estate_preferences", where: nil,
                            orderBy: [OrderClause(column: Column(table: "estate_preferences", name: "ord"))],
                            limit: nil, offset: nil, columns: projected ? Self.projection : nil)
                    }
                } else {
                    result = try await storage.rowStore.querySkipCorrupt(
                        table: "estate_preferences", where: nil,
                        orderBy: [OrderClause(column: Column(table: "estate_preferences", name: "ord"))],
                        limit: nil, offset: nil, columns: projected ? Self.projection : nil)
                }
                if scenario == "failure" {
                    Issue.record("the tampered sealed value must fail the scan")
                } else {
                    #expect(result.skipped == (scenario == "skips" ? 4 : 0))
                    #expect(result.rows.count == 1)
                    #expect(result.rows.first?["ord"] == .int(0))
                }
            } catch {
                #expect(scenario == "failure")
                if case StorageError.corruptStoredValue = error {
                    Issue.record("the failure after the skip must not be corruptStoredValue")
                }
            }
            let expected: [String]
            switch scenario {
            case "skips":
                expected = ["lenient scan skipped 4 row(s) in table 'estate_preferences': column 'filedAt': timestamp is outside 0001-9999; column 'fp': postgres read failed: fingerprint is 2 bytes, not 32; first out-of-range timestamp: postgres read failed: timestamp infinity is outside 0001-01-01T00:00:00.000Z to 9999-12-31T23:59:59.999Z"]
            case "failure":
                expected = ["lenient scan skipped 1 row(s) in table 'estate_preferences': column 'filedAt': timestamp is outside 0001-9999; first out-of-range timestamp: postgres read failed: timestamp infinity is outside 0001-01-01T00:00:00.000Z to 9999-12-31T23:59:59.999Z"]
            default:
                expected = []
            }
            #expect(capture.lines.withLock { $0 } == expected)
        } catch {
            await storage.close()
            throw error
        }
        await storage.close()
    }
}
