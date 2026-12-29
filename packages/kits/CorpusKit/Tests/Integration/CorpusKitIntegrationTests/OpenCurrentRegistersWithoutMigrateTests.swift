import CorpusKit
import CorpusKitTestSupport
import PersistenceKitSQLite
import Testing

@Suite(.serialized, .scratchDirectory)
struct OpenCurrentRegistersWithoutMigrateTests {
    @Test(arguments: [false, true])
    func corpusOpen(current: Bool) async throws {
        let first = try makeScratchStorage()
        if current {
            do {
                _ = try await Corpus(storage: first, models: [.deterministic])
            }
            await first.close()
        }
        let storage = MigrateRecordingStorage(inner: current
            ? try SQLiteStorage(configuration: first.configuration) : first)
        do {
            _ = try await Corpus(storage: storage, models: [.deterministic])
        }
        let expected = ["CorpusKit", "CorpusKitBasis", "CorpusKitCounts", "CorpusKitErasures",
                        "CorpusKitRemovedSources", "CorpusKitSyncEngineState", "InvertedIndexStore", "SynapseKit"]
        if current {
            #expect(storage.migratedKitIDs.isEmpty)
            #expect(storage.openedKitIDs.sorted() == expected.sorted())
        } else {
            #expect(storage.migratedKitIDs.sorted() == expected.sorted())
        }
        await storage.close()
    }

    @Test(arguments: [false, true])
    func standaloneEngineOpen(current: Bool) async throws {
        let first = try makeScratchStorage()
        let configuration = try CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent)
        if current {
            do {
                _ = try await CorpusContentEngine(
                    storage: first, configuration: configuration,
                    source: CorpusDocumentStore(storage: first), models: [.deterministic])
            }
            await first.close()
        }
        let storage = MigrateRecordingStorage(inner: current
            ? try SQLiteStorage(configuration: first.configuration) : first)
        do {
            _ = try await CorpusContentEngine(
                storage: storage, configuration: configuration,
                source: CorpusDocumentStore(storage: storage), models: [.deterministic])
        }
#if CORPUSKIT_STANDALONE_PASSAGES
        let expected = ["CorpusKitBasis", "CorpusKitCounts", "CorpusKitDocuments", "CorpusKitIndexConfiguration",
                        "CorpusKitIndexState", "CorpusKitProviderConfiguration", "CorpusKitProviderCoverage",
                        "CorpusKitStandalone", "CorpusKitSyncEngineState", "InvertedIndexStore", "SynapseKit",
                        "SynapseKitClaims"]
#else
        let expected = ["CorpusKitBasis", "CorpusKitCounts", "CorpusKitDocuments", "CorpusKitIndexState",
                        "CorpusKitProviderConfiguration", "CorpusKitProviderCoverage", "CorpusKitStandalone",
                        "CorpusKitSyncEngineState", "InvertedIndexStore", "SynapseKit", "SynapseKitClaims"]
#endif
        if current {
            #expect(storage.migratedKitIDs.isEmpty)
            #expect(storage.openedKitIDs.sorted() == expected.sorted())
        } else {
            #expect(storage.migratedKitIDs.sorted() == expected.sorted())
        }
        await storage.close()
    }
}
