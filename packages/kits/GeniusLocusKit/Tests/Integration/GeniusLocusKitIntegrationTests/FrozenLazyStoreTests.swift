import Foundation
import Testing
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import SQLCipher
import SubstrateTypes
@testable import GeniusLocusKit

@Suite(.serialized, .scratchDirectory)
struct FrozenLazyStoreTests {
    @Test(arguments: ["kg", "diary", "fingerprint"])
    func firstFrozenReadLeavesEstateBytesUnchanged(store: String) async throws {
        let url = TestScratch.directory.appendingPathComponent("frozen-\(UUID().uuidString).sqlite")
        let token = try #require(try EstateDatabaseClassifier.sqliteFile(at: url))
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
        let owner = OwnerCredentials(ownerIdentifier: "fact-off")
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: factOffNow)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner,
                                        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: factOffNow)
        _ = try await GLKMigrationCatalog.createCurrentLayout(
            kit: kit, handle: handle, newDatabase: token, now: factOffNow)
        try await kit.wireGLKSubstores(
            for: handle, backingStorage: storage, embeddingModels: [.deterministic], now: factOffNow)
        try await kit.close(handle)
        await storage.close()
        try deleteManifestDefault(at: url, key: "provenance_bitmap_version")

        let reopenedStorage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
        let reopenedKit = GeniusLocusKit()
        let reopenedHandle = try await reopenedKit.open(
            storage: reopenedStorage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), frozen: true, now: factOffNow)
        try await reopenedKit.wireGLKSubstores(
            for: reopenedHandle, backingStorage: reopenedStorage,
            embeddingModels: [.deterministic], frozen: true, now: factOffNow)
        let before = estateBytes(at: url)
        switch store {
        case "kg":
            let kgStore = try await reopenedKit.ensureKGStore(for: reopenedHandle, now: factOffNow)
            #expect(try await kgStore.getKGFact(id: "missing-fact") == nil)
        case "fingerprint":
            let fingerprintStore = try await reopenedKit.ensureFingerprintStore(
                for: reopenedHandle, now: factOffNow)
            #expect(try await fingerprintStore.getDrawer(id: "missing-drawer") == nil)
        default:
            let entries = try await reopenedKit.readDiaryEntries(
                in: reopenedHandle, agentName: "test", now: factOffNow)
            #expect(entries.isEmpty)
        }
        let after = estateBytes(at: url)
        #expect(after[""] == before[""])
        #expect(after["-wal"] == before["-wal"])
        try await reopenedKit.close(reopenedHandle)
        await reopenedStorage.close()
    }

    private func deleteManifestDefault(at url: URL, key: String) throws {
        var db: OpaquePointer?
        try #require(try SQLiteOpen.sqliteOpenV2(url.path, &db,
            SQLITE_OPEN_READWRITE | SQLITE_OPEN_FULLMUTEX, nil) == SQLITE_OK)
        let connection = try #require(db)
        defer { sqlite3_close_v2(connection) }
        try #require(sqlite3_exec(connection,
            "DELETE FROM manifest WHERE key = '\(key)'", nil, nil, nil) == SQLITE_OK)
        try #require(sqlite3_changes(connection) == 1)
    }
}
