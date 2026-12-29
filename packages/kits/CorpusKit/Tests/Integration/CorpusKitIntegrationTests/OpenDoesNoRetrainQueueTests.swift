import CorpusKit
import CorpusKitProviders
import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import Testing

@Suite(.serialized, .scratchDirectory)
struct OpenDoesNoRetrainQueueTests {
    @Test func changedConfigurationOpenQueuesOneTrainingJob() async throws {
        let storage = try makeScratchStorage()
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        _ = try await CorpusContentEngine(standaloneOn: storage, models: [.deterministic])
        try await CorpusDocumentStore(storage: storage).put("harbour ferry lantern", id: "a", now: now)
        let configuration = CorpusProviderConfigurationStore(storage: storage)
        try await configuration.markCurrent("earlier-generation", now: now)
        let queueStorage = try SQLiteStorage(configuration: storage.configuration.queueSibling(filename: "queue.sqlite"))
        try await PersistenceKitBackend.openSchema(on: queueStorage)
        let queue = QueueKit(backend: PersistenceKitBackend(storage: queueStorage))

        for _ in 0..<2 {
            let engine = try await CorpusContentEngine(
                standaloneOn: storage, models: [.randomIndexing(provider: RandomIndexingProvider())])
            try await engine.reconcileConfiguredProviders(now: now)
            #expect(try await engine.basisRetrainOwed())
            #expect(try await configuration.generationToken() == "earlier-generation")
            let jobs = try await queue.liveJobs(stream: StreamID(rawValue: "corpus-provider-train"))
            #expect(jobs.count == 1)
            #expect(jobs.first?.id.rawValue.hasPrefix("provider-train:") == true)
        }
        await queueStorage.close()
        await storage.close()
    }
}
