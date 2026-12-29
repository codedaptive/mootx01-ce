import Foundation
import GeniusLocusKitTestSupport
import Testing
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitInMemory
import PersistenceKitSQLite
import GeniusLocusKitSchemaMigrations
@testable import GeniusLocusKit

// Shared setup for the CreationEntryTests suite: the current-layout kit ids, the InMemory and
// SQLite estates opened as every host opens them, and the layout and refusal expectations.

extension CreationEntryTests {
    /// The kit ids the creation entry records: the composite and its components.
    var currentLayout: [String] {
        ["GeniusLocusKit", "LocusKit", "GLKEstateFormat"] + layoutAfterTheStore
    }

    /// The component schemas a refusal must leave unregistered. LocusKit's own
    /// row comes from estate creation, and the format store's from a stamp.
    var layoutAfterTheStore: [String] {
        ["SynapseKit", "SynapseKitClaims", "CorpusKitIndexState", "CorpusKitProviderCoverage",
         "CorpusKitProviderConfiguration", "InvertedIndexStore", "CorpusKitBasis", "CorpusKitCounts",
         "CorpusKitAttached", "GeniusLocusKit.grants", "GeniusLocusKitMatrixRecords",
         "GeniusLocusKitDerivations", "LocusKitFactDerivations", "CorpusKitWingLexicon",
         "LocusKitCanonicalFactValues", "GeniusLocusKitPreferredWorker"]
    }

    func open(_ storage: any Storage) async throws -> (GeniusLocusKit, EstateHandle) {
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner,
                                        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        return (kit, handle)
    }

    /// An InMemory estate; `classify` runs before the store opens on it.
    func inMemoryEstate() async throws -> (EstateDatabaseState, GeniusLocusKit, EstateHandle, any Storage) {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let state = try await EstateDatabaseClassifier.classify(storage: storage)
        let (kit, handle) = try await open(storage)
        return (state, kit, handle, storage)
    }

    /// A SQLite estate at `url`; `sqliteFile` runs before the store opens on it.
    func sqliteEstate(at url: URL) async throws -> (NewEstateDatabase?, GeniusLocusKit, EstateHandle, SQLiteStorage) {
        let token = try EstateDatabaseClassifier.sqliteFile(at: url)
        let storage = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
        let (kit, handle) = try await open(storage)
        return (token, kit, handle, storage)
    }

    func scratchURL(_ name: String) -> URL {
        TestScratch.directory.appendingPathComponent("\(name)-\(UUID().uuidString).sqlite3")
    }

    func expectCurrentLayout(_ storage: any Storage) async throws {
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .current, "stamped current")
        for schema in currentLayout {
            #expect(try await storage.currentSchemaVersion(for: schema) > 0, "\(schema) is registered")
        }
    }

    func expectNothingCreated(_ storage: any Storage) async throws {
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == nil, "no stamp was written")
        for schema in layoutAfterTheStore {
            #expect(try await storage.currentSchemaVersion(for: schema) == 0, "\(schema) was not created")
        }
    }

    func expectPrepareRefuses(_ kit: GeniusLocusKit, _ handle: EstateHandle, _ storage: any Storage) async throws {
        await #expect(throws: GLKMigrationCatalogError.migrationRequired(cause: .unstamped)) {
            _ = try await GLKMigrationCatalog.prepare(kit: kit, handle: handle, now: now)
        }
        try await expectNothingCreated(storage)
        await #expect(throws: GLKMigrationCatalogError.migrationRequired(cause: .unstamped)) {
            _ = try await GLKMigrationCatalog.upgrade(kit: kit, handle: handle, admission: mintSchemaUpgradeAdmission(), queue: makeInMemoryQueue(), now: now)
        }
        try await expectNothingCreated(storage)
    }
}
