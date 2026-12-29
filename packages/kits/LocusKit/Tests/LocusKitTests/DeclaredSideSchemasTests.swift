import Foundation
import Testing
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
@testable import LocusKit

@Suite("A DrawerStore open attaches LocusKit's side declarations; the binding probe reads the catalog",
       .scratchDirectory)
struct DeclaredSideSchemasTests {
    private let sideKitIDs = [
        FactDerivationBindingStore.schemaDeclaration.kitID,
        FactCanonicalValueStore.schemaDeclaration.kitID,
        RecallRating.schema.kitID,
    ]

    private var compositeBindingsSchema: SchemaDeclaration {
        SchemaDeclaration(kitID: "TestComposite", version: 1,
                          tables: FactDerivationBindingStore.schemaDeclaration.tables)
    }

    @Test("B1: a reopened estate attaches every side declaration and reads its rating back")
    func aReopenedEstateAttachesEverySideDeclaration() async throws {
        let url = TestStorage.tempURL()
        let updatedAt = Date(timeIntervalSince1970: 1_700_000_000)
        do {
            let first = SideSchemaRecordingStorage(base: TestStorage.sqlite(url))
            let store = try await DrawerStore(storage: first, now: updatedAt)
            #expect(try await first.tableExists("recall_ratings"))
            try await store.upsertRecallRatings([
                RecallRating(drawerID: "drawer-1", rating: 1.5, contests: 3, updatedAt: updatedAt)])
            #expect(first.migrated.isEmpty)
            try await first.open(schema: FactDerivationBindingStore.schemaDeclaration)
            try await first.open(schema: FactCanonicalValueStore.schemaDeclaration)
            await first.close()
        }
        let recording = SideSchemaRecordingStorage(base: TestStorage.sqlite(url))
        let store = try await DrawerStore(storage: recording, now: updatedAt)
        for kit in sideKitIDs {
            #expect(recording.attached.contains(kit), "openExisting for \(kit); got \(recording.attached)")
        }
        let ratings = try await store.recallRatings(ids: ["drawer-1"])
        #expect(ratings["drawer-1"]?.contests == 3)
        #expect(ratings["drawer-1"]?.rating == 1.5)
        #expect(ratings["drawer-1"]?.updatedAt == updatedAt)
    }

    @Test func populatedEstateWithoutRatingsRequiresUpgrade() async throws {
        let storage = SideSchemaRecordingStorage(base: InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)))
        try await LocusKitSchema.openCurrent(storage)
        try await DrawerStore.populateV1ManifestDefaults(storage: storage, now: TestInstant.now)
        #expect(try await storage.currentSchemaVersion(for: "GLKRecallRatings") == 0)
        let store = try await DrawerStore(storage: storage, now: TestInstant.now)
        #expect(try await !storage.tableExists("recall_ratings"))
        await #expect(throws: StorageError.invalidQuery(detail: "upsert: table recall_ratings not found")) {
            try await store.upsertRecallRatings([
                RecallRating(drawerID: "drawer-1", rating: 1.5, contests: 3, updatedAt: TestInstant.now)])
        }
        #expect(storage.migrated.isEmpty)
        #expect(try await storage.currentSchemaVersion(for: "GLKRecallRatings") == 0)
        #expect(try await !storage.tableExists("recall_ratings"))
    }

    @Test func frozenOpenWithoutRatingsDoesNotCreateTheTable() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await LocusKitSchema.openCurrent(storage)
        try await DrawerStore.populateV1ManifestDefaults(storage: storage, now: TestInstant.now)
        #expect(try await !storage.tableExists("recall_ratings"))
        let store = try await DrawerStore(storage: storage, frozen: true, now: TestInstant.now)
        #expect(try await store.recallRatings(ids: ["drawer-1"]).isEmpty)
        #expect(try await !storage.tableExists("recall_ratings"))
    }

    @Test("B2: a bare estate has no existing side declaration to attach")
    func aBareEstateHasNoExistingSideDeclaration() async throws {
        let recording = SideSchemaRecordingStorage(base: TestStorage.sqlite(TestStorage.tempURL()))
        _ = try await DrawerStore(storage: recording, now: TestInstant.now)
        for kit in sideKitIDs {
            #expect(!recording.attached.contains(kit), "no openExisting for \(kit); got \(recording.attached)")
        }
    }

    @Test("B3: a binding table under another kit's namespace is the protocol",
          arguments: ["sqlite", "inmemory"])
    func aBindingTableUnderAnotherNamespaceIsTheProtocol(backend: String) async throws {
        let storage: any Storage = backend == "sqlite"
            ? TestStorage.sqlite(TestStorage.tempURL())
            : InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.open(schema: compositeBindingsSchema)
        #expect(try await storage.currentSchemaVersion(for: "LocusKitFactDerivations") == 0)
        #expect(try await FactDerivationBindingStore.hasProtocolSchema(storage: storage))
    }

    @Test("B4: a failing table lookup is thrown by the probe")
    func aFailingTableLookupIsThrownByTheProbe() async throws {
        let base = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await base.open(schema: SchemaDeclaration(kitID: "unrelated", version: 1, tables: [
            TableDeclaration(name: "items", columns: [.text("id")], primaryKey: ["id"])]))
        let failing = SideSchemaRecordingStorage(base: base, failingTableExists: true)
        await #expect(throws: CatalogUnreachable.self) {
            _ = try await FactDerivationBindingStore.hasProtocolSchema(storage: failing)
        }
    }
}
