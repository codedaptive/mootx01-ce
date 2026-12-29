import Foundation
import Testing
import GeniusLocusKit
import GeniusLocusKitTestSupport
import PersistenceKit
import PersistenceKitSQLite
import SQLCipher

@Suite(.serialized, .scratchDirectory)
struct LayoutRefusalTextTests {
    private func fixture(unstamped: Bool) async throws -> URL {
        let url = TestScratch.directory.appendingPathComponent("layout-\(UUID().uuidString).sqlite")
        do {
            let storage = try SQLiteStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
            try await EstateFormatStore(storage: storage).stamp(.current, now: Date(timeIntervalSince1970: 0))
        }
        var db: OpaquePointer?
        try #require(try SQLiteOpen.sqliteOpenV2(url.path, &db,
            SQLITE_OPEN_READWRITE | SQLITE_OPEN_FULLMUTEX, nil) == SQLITE_OK)
        let connection = try #require(db)
        defer { sqlite3_close_v2(connection) }
        let sql = unstamped
            ? "DELETE FROM glk_estate_format; DELETE FROM _storagekit_migrations WHERE kit_id = 'GLKEstateFormat'"
            : "DELETE FROM _storagekit_migrations WHERE kit_id = 'persistence-kit-layout'"
        try #require(sqlite3_exec(connection, sql, nil, nil, nil) == SQLITE_OK)
        try #require(sqlite3_changes(connection) == 1)
        return url
    }

    @Test(arguments: [0, 1, 2])
    func layoutRefusalLeavesBytesUnchanged(operation: Int) async throws {
        let url = try await fixture(unstamped: false)
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
        let before = estateBytes(at: url)
        switch operation {
        case 0:
            let error = try await #require(throws: EstateFormatError.migrationRequired(
                current: .current, cause: .storageLayout(stored: 0, required: 1))) {
                try await EstateFormatStore(storage: storage).requireCurrent()
            }
            #expect(error.description == "estate storage layout requires migration: persistence-kit-layout at 0, current 1; run mootx01 upgrade with the estate stopped")
        case 1:
            await #expect(throws: EstateFormatError.migrationRequired(
                current: .current, cause: .storageLayout(stored: 0, required: 1))) {
                try await EstateDatabaseClassifier.classifyExistingSQLite(storage: storage)
            }
        default:
            await #expect(throws: EstateFormatError.migrationRequired(
                current: .current, cause: .storageLayout(stored: 0, required: 1))) {
                try await EstateDatabaseClassifier.classify(storage: storage)
            }
        }
        #expect(estateBytes(at: url) == before)
    }

    @Test
    func unstampedRefusal() async throws {
        let url = try await fixture(unstamped: true)
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
        do {
            try await EstateFormatStore(storage: storage).requireCurrent()
            Issue.record("Expected an unstamped migration refusal")
        } catch let error as EstateFormatError {
            #expect(error == .migrationRequired(current: .current, cause: .unstamped))
            #expect(error.description == "estate is initialized but carries no format stamp; run mootx01 upgrade with the estate stopped")
        }
    }
}
