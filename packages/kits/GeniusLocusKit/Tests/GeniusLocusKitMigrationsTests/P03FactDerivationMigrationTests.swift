import Foundation
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitInMemory
import Testing

@testable import GeniusLocusKit

@Suite("P03 fact derivation format migration", .serialized)
struct P03FactDerivationMigrationTests {
    private let now = Date(timeIntervalSince1970: 1_700_000_000)
    private let tables = [
        "derivation_results", "derivation_result_parts", "derivation_acceptance",
        "fact_derivation_bindings",
    ]

    /// An unstamped estate, and the classifier's token taken before the store
    /// opened on it.
    private func openEstate(_ ownerID: String) async throws
        -> (GeniusLocusKit, EstateHandle, InMemoryStorage, NewEstateDatabase)
    {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: ownerID)
        let newDatabase = try await newEstateDatabase(storage)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        return (kit, handle, storage, newDatabase)
    }

    private func tableExists(_ name: String, storage: any Storage) async -> Bool {
        do {
            _ = try await storage.rowStore.count(table: name, where: nil)
            return true
        } catch {
            return false
        }
    }

    @Test("fresh estates receive current P03 layout without a historical migration")
    func freshEstateGetsCurrentLayout() async throws {
        let (kit, handle, storage, newDatabase) = try await openEstate("p03-fresh-format")
        let prepared = try await GLKMigrationCatalog.createCurrentLayout(
            kit: kit, handle: handle, newDatabase: newDatabase, now: now)
        #expect(prepared.format == .current)
        #expect(!prepared.migrated)
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .current)
        for table in tables {
            #expect(await tableExists(table, storage: storage), "current layout must include \(table)")
        }
    }

    @Test("1.10 requires offline upgrade, preserves legacy facts, stamps last, and retries idempotently")
    func stampedEstateMigratesAndRetries() async throws {
        let (kit, handle, storage, _) = try await openEstate("p03-upgrade-format")
        let legacyFact = KGFact(id: "p03-preupgrade-manual", subject: "Dublin", predicate: "capital-of",
            object: "Ireland", sourceDrawerID: "", addedBy: "human", filedAt: now)
        try await DrawerStore(storage: storage, now: now).addKGFact(legacyFact)
        try await EstateFormatStore(storage: storage).stamp(.v1_10, now: now)

        await #expect(throws: GLKMigrationCatalogError.migrationRequired(cause: .formatStamp(stored: .v1_10, required: .current))) {
            try await GLKMigrationCatalog.prepare(kit: kit, handle: handle, now: now)
        }
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .v1_10,
            "a refused online attempt must retain the old format stamp")

        let preparation: GLKMigrationPreparation?
        do {
            preparation = try await GLKMigrationCatalog.upgrade(kit: kit, handle: handle,
                admission: mintSchemaUpgradeAdmission(), queue: makeInMemoryQueue(), now: now)
        } catch {
            Issue.record("offline migration must complete its schema checks before stamping: \(error)")
            preparation = nil
        }
        #expect(preparation?.format == .current)
        #expect(preparation?.migrated == true)
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .current,
            "the current stamp is written only after the P03 declarations are present")
        for table in tables {
            #expect(await tableExists(table, storage: storage), "offline upgrade must create \(table)")
        }
        #expect(try await DrawerStore(storage: storage, now: now).allKGFacts().contains { $0.id == legacyFact.id },
            "offline schema migration preserves pre-existing manual facts")

        let retry = try await GLKMigrationCatalog.upgrade(kit: kit, handle: handle,
            admission: mintSchemaUpgradeAdmission(), queue: makeInMemoryQueue(), now: now.addingTimeInterval(1))
        #expect(retry.format == .current && !retry.migrated)
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .current)
    }
}
