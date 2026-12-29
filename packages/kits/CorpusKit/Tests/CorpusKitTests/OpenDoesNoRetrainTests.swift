import CorpusKit
import CorpusKitProviders
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing

@Suite(.serialized)
struct OpenDoesNoRetrainTests {
    @Test func openLeavesRetrainOwed() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        _ = try await CorpusContentEngine(standaloneOn: storage, models: [.deterministic])
        try await CorpusDocumentStore(storage: storage).put("harbour ferry lantern", id: "a", now: now)

        let engine = try await CorpusContentEngine(
            standaloneOn: storage, models: [.randomIndexing(provider: RandomIndexingProvider())])
        try await engine.reconcileConfiguredProviders(now: now)

        for table in ["corpus_provider_basis", "corpus_provider_coverage", "corpus_provider_configuration"] {
            #expect(try await storage.rowStore.count(table: table, where: nil) == 0)
        }
        #expect(try await engine.basisRetrainOwed())
    }

    @Test(arguments: ["train", "empty", "reopen"])
    func runProviderTrainDuty(_ scenario: String) async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        func open() async throws -> CorpusContentEngine {
            try await CorpusContentEngine(
                standaloneOn: storage, models: [.randomIndexing(provider: RandomIndexingProvider())])
        }
        let engine = try await open()
        try await CorpusDocumentStore(storage: storage).put("harbour ferry lantern", id: "a", now: now)
        _ = try await engine.indexContentStructural(id: "a", now: now)
        let configuration = CorpusProviderConfigurationStore(storage: storage)
        #expect(try await configuration.generationToken() == nil)
        try await engine.reconcileConfiguredProviders(now: now)
        #expect(try await engine.runProviderTrainDuty(now: now))
        switch scenario {
        case "train":
            #expect(try await !engine.basisRetrainOwed())
            #expect(try await engine.coveredCount(modelID: "random-indexing-v1") == 1)
            #expect(try await configuration.generationToken() != nil)
        case "empty":
            #expect(try await !engine.runProviderTrainDuty(now: now))
        default:
            let reopened = try await open()
            try await reopened.reconcileConfiguredProviders(now: now)
            #expect(try await !reopened.runProviderTrainDuty(now: now))
        }
    }
}
