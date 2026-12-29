import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import SQLCipher
import Testing

@Suite struct AdmitTests {
    struct Row: Sendable, CustomTestStringConvertible {
        let name: String
        let stamp: EstateFormatVersion?
        var olderLayout = false
        let refusal: String?

        var testDescription: String { name }
    }

    @Test(arguments: [
        Row(name: "current", stamp: .v1_19, refusal: nil),
        Row(name: "unstamped", stamp: nil,
            refusal: "estate is initialized but carries no format stamp; run mootx01 upgrade with the estate stopped"),
        Row(name: "older stamp", stamp: .v1_18,
            refusal: "estate format 1.18 requires migration to 1.19; run mootx01 upgrade with the estate stopped"),
        Row(name: "newer stamp", stamp: EstateFormatVersion(major: 9, minor: 0),
            refusal: "estate format 9.0 is newer than this GLK 1.19 runtime"),
        Row(name: "older layout", stamp: .v1_19, olderLayout: true,
            refusal: "estate storage layout requires migration: persistence-kit-layout at 0, current 1; run mootx01 upgrade with the estate stopped"),
    ])
    func onlineAdmissionPassesOnlyACurrentEstateAndWritesNothing(_ row: Row) async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let url = directory.appendingPathComponent("estate.sqlite")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5)))
        try await storage.open(schema: LocusKitSchema.schema)
        if let stamp = row.stamp {
            try await EstateFormatStore(storage: storage).stamp(stamp, now: Date(timeIntervalSince1970: 0))
        }
        if row.olderLayout { try removeLayoutRow(url) }

        let before = estateBytes(at: url)
        if let refusal = row.refusal {
            let error = try await #require(throws: GLKMigrationCatalogError.self) {
                try await GLKMigrationCatalog.admit(storage: storage, offlineUpgrade: false)
            }
            #expect(error.description == refusal)
        } else {
            #expect(try await GLKMigrationCatalog.admit(storage: storage, offlineUpgrade: false) == .current)
        }
        #expect(estateBytes(at: url) == before)
        await storage.close()
    }

    private func removeLayoutRow(_ url: URL) throws {
        var connection: OpaquePointer?
        try #require(try SQLiteOpen.sqliteOpenV2(
            url.path, &connection, SQLITE_OPEN_READWRITE | SQLITE_OPEN_FULLMUTEX, nil) == SQLITE_OK)
        defer { sqlite3_close_v2(connection) }
        try #require(sqlite3_exec(connection,
            "DELETE FROM _storagekit_migrations WHERE kit_id = 'persistence-kit-layout'", nil, nil, nil) == SQLITE_OK)
        try #require(sqlite3_changes(connection) == 1)
    }
}
