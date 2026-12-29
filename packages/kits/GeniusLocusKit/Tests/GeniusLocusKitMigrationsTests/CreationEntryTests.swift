import Foundation
import Testing
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import GeniusLocusKitSchemaMigrations
@testable import GeniusLocusKit

@Suite("Creation entry: the stamp only for a new database (S-195, S-213)", .scratchDirectory)
struct CreationEntryTests {
    let now = Date(timeIntervalSince1970: 1_790_400_000)
    let owner = OwnerCredentials(ownerIdentifier: "owner-creation-entry")

    // MARK: G1

    @Test("G1: a new in-memory database takes the current layout")
    func newInMemoryDatabaseTakesTheCurrentLayout() async throws {
        let (state, kit, handle, storage) = try await inMemoryEstate()
        guard case let .new(token) = state else { Issue.record("a never-opened storage is new, got \(state)"); return }
        let prep = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: handle, newDatabase: token, now: now)
        #expect(prep == GLKMigrationPreparation(format: .current, migrated: false, migrationState: nil))
        try await expectCurrentLayout(storage)
    }

    @Test("G1: a new SQLite database (absent path, zero-length file) takes the current layout", arguments: [false, true])
    func newSQLiteDatabaseTakesTheCurrentLayout(zeroLength: Bool) async throws {
        let url = scratchURL("creation-new")
        if zeroLength { #expect(FileManager.default.createFile(atPath: url.path, contents: Data())) }
        let (token, kit, handle, storage) = try await sqliteEstate(at: url)
        let newDatabase = try #require(token, "an absent path or a zero-length file is new")
        _ = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: handle, newDatabase: newDatabase, now: now)
        try await expectCurrentLayout(storage)
        await storage.close()
    }

    // MARK: G2

    @Test("G2: an initialized in-memory database without a stamp is refused by prepare, online and offline")
    func initializedInMemoryWithoutStampIsRefused() async throws {
        let (_, kit, handle, storage) = try await inMemoryEstate()
        try await expectPrepareRefuses(kit, handle, storage)
    }

    @Test("G2: an initialized SQLite database without a stamp is refused by prepare, online and offline")
    func initializedSQLiteWithoutStampIsRefused() async throws {
        let url = scratchURL("creation-initialized")
        let first = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
        _ = try await LocusKit.Estate.create(storage: first, owner: owner, now: now)
        await first.close()
        let (token, kit, handle, storage) = try await sqliteEstate(at: url)
        #expect(token == nil, "an initialized file is not new")
        try await expectPrepareRefuses(kit, handle, storage)
        await storage.close()
    }

    @Test("the refusals name their remedy")
    func refusalsNameTheirRemedy() {
        #expect(GLKMigrationCatalogError.migrationRequired(cause: .unstamped).description
            == "estate is initialized but carries no format stamp; run mootx01 upgrade with the estate stopped")
        #expect(GLKMigrationCatalogError.notNewDatabase(found: .v1_17).description
            == "estate format 1.17 is already stamped; only a new database takes the current layout")
        #expect(GLKMigrationCatalogError.tokenForAnotherDatabase.description
            == "the new-database token was minted for another database")
    }

    @Test("a token minted for another database is refused by the creation entry")
    func aTokenMintedForAnotherDatabaseIsRefusedByCreateCurrentLayout() async throws {
        let storageA = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let state = try await EstateDatabaseClassifier.classify(storage: storageA)
        guard case let .new(token) = state else { Issue.record("new, got \(state)"); return }
        let (_, kit, handle, storageB) = try await inMemoryEstate()

        await #expect(throws: GLKMigrationCatalogError.tokenForAnotherDatabase) {
            _ = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: handle, newDatabase: token, now: now)
        }
        try await expectNothingCreated(storageB)
    }

    // MARK: G4

    @Test("G4: a token taken before a stamp cannot be spent on the stamped estate", arguments: [EstateFormatVersion.current, .v1_17])
    func tokenCannotBeSpentOnAStampedEstate(stamp: EstateFormatVersion) async throws {
        let (state, kit, handle, storage) = try await inMemoryEstate()
        guard case let .new(token) = state else { Issue.record("new, got \(state)"); return }
        try await EstateFormatStore(storage: storage).stamp(stamp, now: now)
        await #expect(throws: GLKMigrationCatalogError.notNewDatabase(found: stamp)) {
            _ = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: handle, newDatabase: token, now: now)
        }
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == stamp, "the stamp is unchanged")
        for schema in layoutAfterTheStore {
            #expect(try await storage.currentSchemaVersion(for: schema) == 0, "\(schema) was not created")
        }
    }
}
