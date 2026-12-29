#if GLK_MIGRATION_V1_5_TO_V1_6

import CorpusKit
import Foundation
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitInMemory
import PersistenceKitSQLite
import Testing
@testable import GeniusLocusKitSchemaMigrations

@testable import GeniusLocusKit

// IndexCompositionColumnDropMigrationTests: the unstamped refusal, the SQLite estate losing the column
// and keeping the row, and the chain from v1_4.

extension IndexCompositionColumnDropMigrationTests {

    // MARK: §4 Unstamped estate (nil stamp): refused, never stamped (S-195, S-213)

    @Test
    func unstampedEstateIsRefusedWithoutRunningTheCapsule() async throws {
        let storage = inMemory()
        _ = try await LocusKit.Estate.create(storage: storage, owner: testOwner, now: testNow)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(
            storage: storage, owner: testOwner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: testNow)
        await #expect(throws: GLKMigrationCatalogError.migrationRequired(cause: .unstamped)) {
            try await GLKMigrationCatalog.upgrade(kit: kit, handle: handle, admission: mintSchemaUpgradeAdmission(), queue: makeInMemoryQueue(), now: testNow)
        }
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == nil)
        #expect(try await storage.currentSchemaVersion(for: checkpointKitID) == 0)
    }

    // MARK: §5 SQLite: the column is physically gone and the row survives

    @Test
    func sqliteEstateLosesTheColumnAndKeepsTheRow() async throws {
        let dir = FileManager.default.temporaryDirectory
            .appendingPathComponent("glk-mig16-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        // Removed on every exit, pass or throw, with everything the estate
        // wrote inside it.
        defer { try? FileManager.default.removeItem(at: dir) }
        let url = dir.appendingPathComponent("estate.sqlite")
        let estateID = UUID()
        // The estate a previous runtime left behind: written through one
        // storage instance that is then closed, so the new runtime below
        // registers no declaration carrying the column (SQLite refuses two
        // kits declaring one table with different layouts in one process;
        // a restarted daemon never sees the old layout's declaration).
        do {
            let writer = try SQLiteStorage(configuration: EstateConfiguration(
                estateID: estateID, backend: .sqlite(url: url, busyTimeout: 5.0)))
            _ = try await LocusKit.Estate.create(storage: writer, owner: testOwner, now: testNow)
            try await writer.migrate(to: legacyCheckpointDeclaration(kitID: "CompositeFixture"))
            try await insertLegacyCheckpoint(writer)
            try await EstateFormatStore(storage: writer).stamp(.v1_5, now: testNow)
            #expect(try await checkpointRow(writer)["composition_policy"] == .text("lex=original;dense=original"))
            await writer.close()
        }
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: estateID, backend: .sqlite(url: url, busyTimeout: 5.0)))
        let kit = GeniusLocusKit()
        let handle = try await kit.open(
            storage: storage, owner: testOwner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: testNow)

        let prep = try await GLKMigrationCatalog.upgrade(kit: kit, handle: handle, admission: mintSchemaUpgradeAdmission(), queue: makeInMemoryQueue(), now: testNow)
        #expect(prep.format == .current)
        let row = try await checkpointRow(storage)
        #expect(row["composition_policy"] == nil)
        #expect(row["content_id"] == .text("content-1"))
        #expect(row["digest"] == .text("digest-1"))
        #expect(try await storage.currentSchemaVersion(for: checkpointKitID)
            == CorpusIndexStateStore.schemaDeclaration.version)

        // A second replay of the ladder is a no-op: dropColumn on an absent
        // column does not error (the addColumn rule in reverse).
        try await storage.migrate(to: CorpusIndexStateStore.schemaDeclaration)
        _ = try await kit.runIndexCompositionColumnDropMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: testNow)
        #expect(try await checkpointRow(storage)["composition_policy"] == nil)
        try await kit.close(handle)
        await storage.close()
    }

    // MARK: §6 Chain from v1_4 ends at current

    #if GLK_MIGRATION_V1_4_TO_V1_5
    @Test
    func v1_4EstateRunsBothCapsulesToCurrent() async throws {
        let storage = inMemory()
        let (kit, handle) = try await makeEstate(storage: storage, stampedAt: .v1_4)
        let prep = try await GLKMigrationCatalog.upgrade(kit: kit, handle: handle, admission: mintSchemaUpgradeAdmission(), queue: makeInMemoryQueue(), now: testNow)
        #expect(prep.format == .current)
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .current)
        #expect(try await checkpointRow(storage)["composition_policy"] == nil)
    }
    #endif
}

#endif // GLK_MIGRATION_V1_5_TO_V1_6
