import Foundation
import GeniusLocusKit
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import SQLCipher
import Testing

@Suite(.scratchDirectory)
struct MissingComponentLedgerTests {
    @Test func missingComponentLedgerRefusesRuntimeOpenWithoutWrites() async throws {
        let url = TestScratch.directory.appendingPathComponent("missing-component.sqlite")
        let configuration = EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5))
        let token = try newEstateDatabase(at: url)
        let storage = try SQLiteStorage(configuration: configuration)
        let owner = OwnerCredentials(ownerIdentifier: "missing-component")
        let now = Date(timeIntervalSince1970: 1_750_000_000)
        let kit = GeniusLocusKit()
        let handle = try await kit.provision(newDatabase: token, storage: storage, owner: owner,
            params: EstateProvisionParams(estateName: "Missing component", kind: .glk,
                zoomWindowLow: 1, zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork",
                syncMode: .none, lifetime: .ephemeral), now: now)
        #expect(try await storage.currentSchemaVersion(for: "GeniusLocusKitMatrixRecords") == 2)
        #expect(try await storage.tableExists("matrix_cells"))
        try await kit.close(handle)
        await storage.close()

        var database: OpaquePointer?
        try #require(try SQLiteOpen.sqliteOpenV2(url.path, &database,
            SQLITE_OPEN_READWRITE | SQLITE_OPEN_FULLMUTEX, nil) == SQLITE_OK)
        let connection = try #require(database)
        try #require(sqlite3_exec(connection,
            "DELETE FROM _storagekit_migrations WHERE kit_id = 'GeniusLocusKitMatrixRecords'",
            nil, nil, nil) == SQLITE_OK)
        try #require(sqlite3_changes(connection) == 1)
        sqlite3_close_v2(connection)

        let reopenedStorage = try SQLiteStorage(configuration: configuration)
        let before = estateBytes(at: url)
        await #expect(throws: EstateFormatError.migrationRequired(current: .v1_19,
            cause: .kitSchema(kit: "GeniusLocusKitMatrixRecords", stored: 0, required: 2))) {
            let reopened = try await kit.open(storage: reopenedStorage, owner: owner,
                identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
            try await kit.wireSubstores(for: reopened, kind: .glk, backingStorage: reopenedStorage, now: now)
            try await kit.close(reopened)
        }
        #expect(estateBytes(at: url) == before)
        await reopenedStorage.close()
    }
}
