import Foundation
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitInMemory
import Testing
@testable import GeniusLocusKit

@Suite("P06 1.11 to 1.12 wing lexicon migration", .serialized)
struct P06WingLexiconMigrationTests {
    private let now = Date(timeIntervalSince1970: 1_790_000_000)

    private func tableExists(_ name: String, storage: any Storage) async -> Bool {
        do { _ = try await storage.rowStore.count(table: name, where: nil); return true }
        catch { return false }
    }

    @Test("a new database's creation entry installs the wing payload schema and current format")
    func freshBareOpenHasCurrentWingSchema() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "p06-fresh-format")
        let newDatabase = try await newEstateDatabase(storage)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        let prepared = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: handle, newDatabase: newDatabase, now: now)
        #expect(prepared.format == .current && !prepared.migrated)
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .current)
        #expect(try await storage.currentSchemaVersion(for: "CorpusKitWingLexicon") >= 1)
        #expect(await tableExists("corpus_wing_lexicon_payload", storage: storage))
    }

    @Test("1.11 migration creates only the P06 schema, preserves source, fact, and P03 rows, and retries")
    func upgradePreservesPriorDataAndIsIdempotent() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "p06-upgrade-format")
        let estate = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let later: Set<String> = ["CorpusKitWingLexicon", FactCanonicalValueStore.schemaDeclaration.kitID,
                                  PreferredWorkerStore.schemaDeclaration.kitID]
        for component in GeniusLocusKitSchema.componentDeclarations where !later.contains(component.kitID) {
            try await storage.open(schema: component)
        }
        try await storage.migrate(to: GeniusLocusKitSchema.historicalMigrationDeclaration(GeniusLocusKitSchema.preP06EstateSchemaDeclaration))
        let drawer = try await estate.capture(CaptureFrame(content: "P06 retained source text",
            channel: .typed, room: "p06-migration", latticeAnchor: .udc("000"),
            addedBy: "p06-tests", embeddingModelID: "deterministic"), now: now)
        let fact = KGFact(id: "p06-preupgrade-fact", subject: "Dublin", predicate: "capital-of",
            object: "Ireland", sourceDrawerID: drawer.id, addedBy: "human", filedAt: now)
        try await DrawerStore(storage: storage, now: now).addKGFact(fact)
        _ = try await storage.rowStore.insert(table: "derivation_results", values: [
            "id": .text("p06-preserved-derivation"), "result_digest": .text("result-digest"),
            "work_key_digest": .text("work-key-digest"), "source_id": .text(drawer.id),
            "task_id": .text("p03-task"), "quality_profile_id": .text("p03-quality"),
            "outcome": .text("complete"), "created_at": .int(1_790_000_000), "envelope": .blob(Data([1, 2, 3])),
        ])
        _ = try await storage.rowStore.insert(table: "fact_derivation_bindings", values: [
            "id": .text(fact.id), "result_id": .text("p06-preserved-derivation"),
            "source_revision_digest": .text("source-revision"), "work_key_digest": .text("work-key-digest"),
            "content_kind": .int(0),
        ])
        try await EstateFormatStore(storage: storage).stamp(.v1_11, now: now)
        #expect(!(await tableExists("corpus_wing_lexicon_payload", storage: storage)))

        try await EstateFormatStore(storage: storage).stamp(.v1_11, now: now)
        try await WingLexiconMigration.run(storage: storage, admission: mintSchemaUpgradeAdmission(), now: now)
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .v1_12)
        #expect(await tableExists("corpus_wing_lexicon_payload", storage: storage))
        #expect(try await DrawerStore(storage: storage, now: now).getDrawer(id: drawer.id)?.content == "P06 retained source text")
        #expect(try await storage.rowStore.count(table: "kg_facts", where:
            .eq(Column(table: "kg_facts", name: "id"), .text(fact.id))) == 1)
        #expect(try await storage.rowStore.count(table: "derivation_results", where: nil) == 1)
        #expect(try await storage.rowStore.count(table: "fact_derivation_bindings", where: nil) == 1)

        try await WingLexiconMigration.run(storage: storage, admission: mintSchemaUpgradeAdmission(), now: now.addingTimeInterval(1))
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .v1_12)
        #expect(try await storage.rowStore.count(table: "derivation_results", where: nil) == 1)
        #expect(try await storage.rowStore.count(table: "fact_derivation_bindings", where: nil) == 1)
    }
}
