import Foundation
@testable import PersistenceKit
@testable import PersistenceKitSQLite
import PersistenceKitTestSupport
import Testing

@Suite(.persistenceScratchDirectory)
struct SQLiteLenientScanSkipSummaryIntegrationTests: WithIndicesDroppedFixture {
    private static let schema = SchemaDeclaration(kitID: "SQLiteSkipSummary", version: 1, tables: [
        TableDeclaration(name: "drawers", columns: [
            .int("ord"), .uuid("id"), .timestamp("filedAt"), .text("content", nullable: true),
            .text("keyID", nullable: true),
        ], primaryKey: ["ord"]),
    ])
    private static let projection = ["ord", "id", "filedAt", "content", "keyID"]
    private static let id = "AAAAAAAA-AAAA-AAAA-AAAA-AAAAAAAAAAAA"

    @Test(arguments: [
        ("skips", false), ("skips", true),
        ("clean", false), ("clean", true),
        ("failure", false), ("failure", true),
    ])
    func querySkipCorrupt(_ scenario: String, _ projected: Bool) async throws {
        let url = PersistenceScratchDirectory.url("skip-summary.sqlite")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5),
            encryptionConfig: scenario == "failure" ? EstateEncryptionConfig(.rowEncryption) : .plaintext,
            cacheConfig: .disabled))
        try await storage.open(schema: Self.schema)
        let capture = SkipSummaryLines()
        let id = try #require(UUID(uuidString: Self.id))
        await storage.setSkipSummarySink { line in capture.lines.withLock { $0.append(line) } }
        do {
            try Self.execute("""
                INSERT INTO drawers (ord, id, filedAt) VALUES
                (0, '\(Self.id)', '2026-06-12T18:02:48.000Z');
                """, at: url)
            if scenario == "skips" {
                try Self.execute("""
                    INSERT INTO drawers (ord, id, filedAt) VALUES
                    (1, '\(Self.id)', 'garbage'),
                    (2, '\(Self.id)', '+2026-06-12T18:02:48.000Z'),
                    (3, '\(Self.id)', '+5 account 1234'),
                    (4, '\(Self.id)', '+58432-12-25T03:04:25.000Z'),
                    (5, 'not-a-uuid', '2026-06-12T18:02:48.000Z');
                    """, at: url)
            }
            if scenario == "failure" {
                try Self.execute("INSERT INTO drawers (ord, id, filedAt) VALUES (1, '\(Self.id)', 'garbage')", at: url)
                _ = try await storage.rowStore.insert(table: "drawers", values: [
                    "ord": .int(2), "id": .uuid(id),
                    "filedAt": .timestamp(Date(timeIntervalSince1970: 0)), "content": .text("sealed"),
                ])
                try Self.execute("UPDATE drawers SET content = X'00' WHERE ord = 2", at: url)
            }
            do {
                let result = try await storage.rowStore.querySkipCorrupt(
                    table: "drawers", where: nil,
                    orderBy: [OrderClause(column: Column(table: "drawers", name: "ord"))],
                    limit: nil, offset: nil, columns: projected ? Self.projection : nil)
                if scenario == "failure" {
                    Issue.record("the tampered sealed value must fail the scan")
                } else {
                    #expect(result.skipped == (scenario == "skips" ? 5 : 0))
                    #expect(result.rows.count == 1)
                    #expect(result.rows.first?["ord"] == .int(0))
                    #expect(result.rows.first?["id"] == .uuid(id))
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
                expected = ["lenient scan skipped 5 row(s) in table 'drawers': column 'filedAt': timestamp does not parse; column 'filedAt': timestamp is outside 0001-9999; column 'id': uuid does not parse; first out-of-range timestamp: +58432-12-25T03:04:25.000Z"]
            case "failure":
                expected = ["lenient scan skipped 1 row(s) in table 'drawers': column 'filedAt': timestamp does not parse"]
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
