import Foundation
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import SubstrateTypes
import Testing

@Suite(.persistenceScratchDirectory)
struct AuditTableExistsIntegrationTests: WithIndicesDroppedFixture {
    @Test func auditTableExistsIsTrueOnASQLiteEstateOpenedTheNormalWay() async throws {
        let url = PersistenceScratchDirectory.url("estate.sqlite")
        let storage = try SQLiteStorage(configuration: Self.configuration(url))
        try await storage.open(schema: Self.schema)
        #expect(try await storage.auditTableExists() == true)
        await storage.close()
    }

    @Test func auditTableExistsIsFalseOnAnAdmittedSQLiteFileWithoutTheTable() async throws {
        let url = PersistenceScratchDirectory.url("plain.sqlite")
        try #require(FileManager.default.createFile(atPath: url.path, contents: Data()))
        try Self.execute("CREATE TABLE items (id TEXT PRIMARY KEY)", at: url)
        let storage = try #require(try SQLiteStorage.admit(configuration: Self.configuration(url)))
        #expect(storage.admittedFileState == .plaintext(journal: .rollback))
        let before = try Data(contentsOf: url)

        #expect(try await storage.auditTableExists() == false)
        #expect(try Data(contentsOf: url) == before)
        await storage.close()
    }

    @Test func auditTableExistsWritesNothingToTheSQLiteFile() async throws {
        let url = PersistenceScratchDirectory.url("no-write.sqlite")
        let initial = try SQLiteStorage(configuration: Self.configuration(url))
        try await initial.open(schema: Self.schema)
        await initial.close()

        do {
            var db: OpaquePointer?
            let rc = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE, nil)
            defer { sqlite3_close(db) }
            try #require(rc == SQLITE_OK)
            var statement: OpaquePointer?
            defer { sqlite3_finalize(statement) }
            try #require(sqlite3_prepare_v2(db, "PRAGMA journal_mode = DELETE", -1, &statement, nil) == SQLITE_OK)
            try #require(sqlite3_step(statement) == SQLITE_ROW)
            let mode = try #require(sqlite3_column_text(statement, 0))
            try #require(String(cString: mode) == "delete")
        }

        let storage = try #require(try SQLiteStorage.admit(configuration: Self.configuration(url)))
        let before = try Data(contentsOf: url)
        #expect(try await storage.auditTableExists() == true)
        #expect(try Data(contentsOf: url) == before)
        await storage.close()
    }

    @Test func auditTableExistsIsFalseForAViewNamedStoragekitAudit() async throws {
        let url = PersistenceScratchDirectory.url("view.sqlite")
        try #require(FileManager.default.createFile(atPath: url.path, contents: Data()))
        try Self.execute("CREATE TABLE items (id TEXT PRIMARY KEY); CREATE VIEW \"_storagekit_audit\" AS SELECT 1 AS x", at: url)
        let storage = try #require(try SQLiteStorage.admit(configuration: Self.configuration(url)))

        #expect(try await storage.auditTableExists() == false)
        await storage.close()
    }

    /// After `close()` the catalog read fails. Only absence answers false, so the
    /// failure must come back as backendError, never as a false answer.
    @Test func auditTableExistsReportsAFailedCatalogReadAsAnError() async throws {
        let url = PersistenceScratchDirectory.url("closed.sqlite")
        let storage = try SQLiteStorage(configuration: Self.configuration(url))
        try await storage.open(schema: Self.schema)
        await storage.close()

        let error = await #expect(throws: StorageError.self) { try await storage.auditTableExists() }
        guard case .backendError? = error else {
            Issue.record("auditTableExists after close: expected backendError, got \(String(describing: error))")
            return
        }
    }

    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func auditTableExistsIsTrueOnPostgresStraightAfterOpen() async throws {
        let url = try #require(PostgreSQLTestDatabase.url)
        let estateID = UUID()
        let storage = PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: estateID, backend: .postgresql(connectionString: url, poolSize: 1),
            encryptionConfig: .plaintext, cacheConfig: .disabled))
        do {
            try await storage.open(schema: Self.schema)
            #expect(try await storage.auditTableExists() == true)
            let indexes = try await PostgreSQLTestDatabase.strings(
                "SELECT indexname::text FROM pg_indexes WHERE schemaname = 'moot' AND tablename = '_storagekit_audit' ORDER BY indexname",
                in: url)
            #expect(indexes.contains("_storagekit_audit_row_chrono"))
            #expect(indexes.contains("_storagekit_audit_chrono"))
        } catch {
            await storage.close()
            throw error
        }
        await storage.close()
    }
}
