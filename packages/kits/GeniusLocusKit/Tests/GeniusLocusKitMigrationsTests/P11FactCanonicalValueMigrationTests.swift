import Foundation
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitInMemory
import Testing
@testable import GeniusLocusKit

@Suite("1.12 to 1.13 canonical fact migration", .serialized)
struct FactCanonicalValueMigrationTests {
    private let now = Date(timeIntervalSince1970: 1_790_100_000)

    private func tableExists(_ name: String, storage: any Storage) async -> Bool {
        do { _ = try await storage.rowStore.count(table: name, where: nil); return true }
        catch { return false }
    }

    @Test("a new database's creation entry admits canonical values before stamping current")
    func freshBareOpenAdmitsCanonicalSchema() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "p11-fresh-format")
        let newDatabase = try await newEstateDatabase(storage)
        _ = try await Estate.create(storage: storage, owner: owner, now: now)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)

        let prepared = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: handle, newDatabase: newDatabase, now: now)
        #expect(prepared.format == .current && !prepared.migrated)
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .current)
        #expect(try await storage.currentSchemaVersion(for: "LocusKitCanonicalFactValues") >= 1)
        #expect(await tableExists("kg_fact_canonical_values", storage: storage))
    }

    @Test("1.12 capsule adds canonical table, preserves P03/P06 rows, and retries")
    func upgradePreservesPriorDataAndIsIdempotent() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "p11-upgrade-format")
        let estate = try await Estate.create(storage: storage, owner: owner, now: now)
        let later: Set<String> = [FactCanonicalValueStore.schemaDeclaration.kitID, PreferredWorkerStore.schemaDeclaration.kitID]
        for component in GeniusLocusKitSchema.componentDeclarations where !later.contains(component.kitID) {
            try await storage.open(schema: component)
        }
        try await storage.migrate(to: GeniusLocusKitSchema.historicalMigrationDeclaration(GeniusLocusKitSchema.preP11EstateSchemaDeclaration))
        let drawer = try await estate.capture(CaptureFrame(content: "P11 retained source text",
            channel: .typed, room: "p11-migration", latticeAnchor: .udc("000"),
            addedBy: "p11-tests", embeddingModelID: "deterministic"), now: now)
        let fact = KGFact(id: "p11-preupgrade-fact", subject: "Dublin", predicate: "capital-of",
            object: "Ireland", sourceDrawerID: drawer.id, addedBy: "human", filedAt: now)
        try await DrawerStore(storage: storage, now: now).addKGFact(fact)
        try await EstateFormatStore(storage: storage).stamp(.v1_12, now: now)
        #expect(!(await tableExists("kg_fact_canonical_values", storage: storage)))

        _ = try await storage.rowStore.insert(table: "derivation_results", values: [
            "id": .text("p11-preserved-derivation"), "result_digest": .text("result-digest"),
            "work_key_digest": .text("work-key-digest"), "source_id": .text("source-1"),
            "task_id": .text("p03-task"), "quality_profile_id": .text("p03-quality"),
            "outcome": .text("complete"), "created_at": .int(1_790_100_000), "envelope": .blob(Data([1, 2, 3])),
        ])
        _ = try await storage.rowStore.insert(table: "corpus_wing_lexicon_payload", values: [
            "model_id": .text("ppmi-v1/wing-1"), "generation": .text("generation-1"),
            "term": .text("term-1"),
            "payload": .blob(Data([4, 5, 6])),
        ])

        try await FactCanonicalValueMigration.run(storage: storage, admission: mintSchemaUpgradeAdmission(), now: now)
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .v1_13)
        #expect(await tableExists("kg_fact_canonical_values", storage: storage))
        #expect(try await DrawerStore(storage: storage, now: now).getDrawer(id: drawer.id)?.content == "P11 retained source text")
        #expect(try await DrawerStore(storage: storage, now: now).allKGFacts().contains { $0.id == fact.id })
        #expect(try await storage.rowStore.count(table: "derivation_results", where: nil) == 1)
        #expect(try await storage.rowStore.count(table: "corpus_wing_lexicon_payload", where: nil) == 1)

        try await FactCanonicalValueMigration.run(storage: storage, admission: mintSchemaUpgradeAdmission(), now: now.addingTimeInterval(1))
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .v1_13)
        #expect(try await storage.rowStore.count(table: "derivation_results", where: nil) == 1)
        #expect(try await storage.rowStore.count(table: "corpus_wing_lexicon_payload", where: nil) == 1)
    }
}
