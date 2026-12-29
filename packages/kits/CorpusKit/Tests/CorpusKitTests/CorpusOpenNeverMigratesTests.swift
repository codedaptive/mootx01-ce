import CorpusKit
import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SynapseKit
import Testing

@Suite("CorpusOpenNeverMigrates", .serialized, .scratchDirectory)
struct CorpusOpenNeverMigratesTests {

    @Test(arguments: SchemaOpener.allCases)
    func freshStoreOpensCurrent(_ opener: SchemaOpener) async throws {
        let storage = try SchemaOpenFixture.scratchStorage()
        try await opener.open(storage)
        for declaration in opener.declarations {
            #expect(try await storage.currentSchemaVersion(for: declaration.kitID) == declaration.version,
                    "\(declaration.kitID)")
        }
        await storage.close()
    }

    @Test(arguments: [SchemaOpener.attachedEngine, .standaloneEngine])
    func freshEngineRecordsComponentVersions(_ opener: SchemaOpener) async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await opener.open(storage)
        var expected: [(String, Int)] = [
            ("CorpusKitIndexState", 5), ("CorpusKitProviderCoverage", 1),
            ("CorpusKitProviderConfiguration", 1), ("InvertedIndexStore", 1),
            ("CorpusKitBasis", 5), ("CorpusKitCounts", 4),
        ]
        if opener == .standaloneEngine {
            expected += [("CorpusKitSyncEngineState", 1), ("CorpusKitDocuments", 2)]
#if CORPUSKIT_STANDALONE_PASSAGES
            expected += [("CorpusKitIndexConfiguration", 1), ("CorpusKitStandalone", 21)]
#else
            expected += [("CorpusKitStandalone", 20)]
#endif
        } else {
            expected += [("CorpusKitAttached", 17)]
        }
        for (kitID, version) in expected {
            #expect(try await storage.currentSchemaVersion(for: kitID) == version, "\(kitID)")
        }
        #expect(CorpusSchemaProfile.attachedDeclaration.tables.isEmpty)
        await storage.close()
    }

    @Test(arguments: SchemaOpener.allCases)
    func currentStoreReopens(_ opener: SchemaOpener) async throws {
        let storage = try SchemaOpenFixture.scratchStorage()
        try await opener.open(storage)
        let before = try await OpenSnapshot.snapshot(storage)
        try await opener.open(storage)
        #expect(try await OpenSnapshot.snapshot(storage) == before)
        await storage.close()
    }

    @Test(arguments: [
        (SchemaOpener.corpus, OlderLedger.basisAtVersion3),
        (.corpus, .legacyVectorRow),
        (.attachedEngine, .legacyVectorRow),
        (.standaloneEngine, .legacyVectorRow),
        (.standaloneEngine, .documentsAtVersion1),
    ])
    func olderStoreRefusedUnchanged(_ opener: SchemaOpener, _ older: OlderLedger) async throws {
        let storage = try SchemaOpenFixture.scratchStorage()
        try await older.seed(storage)
        let before = try await OpenSnapshot.snapshot(storage)
        await #expect(throws: CorpusKitError.migrationRequired(
            stored: older.storedVersion, required: older.upgradedVersion)) {
            try await opener.open(storage)
        }
        #expect(try await OpenSnapshot.snapshot(storage) == before)
        await storage.close()
    }

    @Test(arguments: [(SchemaOpener.attachedEngine, 5), (.corpus, 5)])
    func preSplitAttachedStoreRefusedUnchanged(_ opener: SchemaOpener, _ required: Int) async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.migrate(to: preSplitAttachedDeclaration())
        let before = try await OpenSnapshot.snapshot(storage)
        await #expect(throws: CorpusKitError.migrationRequired(stored: 0, required: required)) {
            try await opener.open(storage)
        }
        #expect(try await OpenSnapshot.snapshot(storage) == before)
        await storage.close()
    }

    @Test(arguments: SchemaOpener.allCases)
    func conflictedVectorLedgerOpens(_ opener: SchemaOpener) async throws {
        let storage = try SchemaOpenFixture.scratchStorage()
        try await opener.open(storage)
        try await storage.migrate(to: SchemaDeclaration(
            kitID: "VectorKit", version: VectorStore.schemaDeclaration.version, tables: []))
        try await opener.open(storage)
        #expect(try await storage.currentSchemaVersion(for: "VectorKit") == VectorStore.schemaDeclaration.version)
        #expect(try await storage.currentSchemaVersion(for: "SynapseKit") == VectorStore.schemaDeclaration.version)
        await storage.close()
    }

    @Test func frozenOpenOverBehindProfileRefusedUnchanged() async throws {
        let url = SchemaOpenFixture.scratchURL()
        let storage = try SchemaOpenFixture.storage(at: url)
        try await SchemaOpener.attachedEngine.open(storage)
        await storage.close()
        #expect(try SchemaOpenFixture.lowerAttachedProfile(url) == 1)
        let reopened = try SchemaOpenFixture.storage(at: url)
        let before = try await OpenSnapshot.snapshot(reopened)
        let current = CorpusSchemaProfile.attachedDeclaration.version
        await #expect(throws: CorpusKitError.migrationRequired(stored: current - 1, required: current)) {
            try await SchemaOpenFixture.openFrozenAttached(reopened)
        }
        #expect(try await OpenSnapshot.snapshot(reopened) == before)
        await reopened.close()
    }
}
