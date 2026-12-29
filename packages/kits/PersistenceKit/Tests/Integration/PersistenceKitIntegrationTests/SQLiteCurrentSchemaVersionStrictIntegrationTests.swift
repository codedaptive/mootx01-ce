import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import Testing

enum SchemaVersionOutcome: Sendable, Equatable {
    case version(Int)
    case refused(storedAs: String)
}

private let nullableLedgerSQL = """
    DROP TABLE _storagekit_migrations;
    CREATE TABLE _storagekit_migrations (kit_id TEXT NOT NULL, version INTEGER, applied_at TEXT NOT NULL, PRIMARY KEY (kit_id));
    """

@Suite(.persistenceScratchDirectory)
struct SQLiteCurrentSchemaVersionStrictIntegrationTests: WithIndicesDroppedFixture {
    @Test(arguments: [
        ("integer maximum", "('a', 3, '2026-01-01'), ('b', 7, '2026-01-01')", "", SchemaVersionOutcome.version(7)),
        ("empty", "", "", .version(0)),
        ("text", "('a', 'abc', '2026-01-01')", "", .refused(storedAs: "TEXT")),
        ("real maximum", "('a', 3, '2026-01-01'), ('b', 9.5, '2026-01-01')", "", .refused(storedAs: "REAL")),
        ("real below integer maximum", "('a', 2.5, '2026-01-01'), ('b', 7, '2026-01-01')", "", .refused(storedAs: "REAL")),
        ("blob", "('a', X'0102', '2026-01-01')", "", .refused(storedAs: "BLOB")),
        ("wide integer", "('a', 2147483648, '2026-01-01')", "", .version(2147483648)),
        ("null", "('a', NULL, '2026-01-01')", nullableLedgerSQL, .refused(storedAs: "NULL")),
        ("null below integer maximum", "('a', NULL, '2026-01-01'), ('b', 7, '2026-01-01')", nullableLedgerSQL,
         .refused(storedAs: "NULL")),
    ])
    func currentSchemaVersion(caseName: String, rows: String, ledgerSQL: String, expected: SchemaVersionOutcome)
        async throws
    {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5), encryptionConfig: .plaintext))
        try await storage.open(schema: SchemaDeclaration(kitID: "setup", version: 1, tables: []))
        var sql = ledgerSQL + "DELETE FROM _storagekit_migrations;"
        if !rows.isEmpty {
            sql += "INSERT INTO _storagekit_migrations (kit_id, version, applied_at) VALUES \(rows);"
        }
        try Self.execute(sql, at: url)
        switch expected {
        case .version(let version):
            #expect(try await storage.currentSchemaVersion() == version, "\(caseName)")
        case .refused(let storedAs):
            do {
                let version = try await storage.currentSchemaVersion()
                Issue.record("\(caseName): expected a refusal, got \(version)")
            } catch StorageError.backendError(let underlying) {
                #expect(underlying.contains("stored as \(storedAs)"), "\(caseName)")
            }
        }
        await storage.close()
    }
}
