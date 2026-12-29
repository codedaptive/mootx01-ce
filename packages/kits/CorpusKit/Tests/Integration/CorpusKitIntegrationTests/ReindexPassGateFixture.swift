// Shared scratch engine and publish-hook setup for reindex pass gate tests.
import CorpusKitProviders
import Foundation
import PersistenceKitSQLite
@testable import CorpusKit
import CorpusKitTestSupport

func makeReindexPassGateFixture(now: Date, model: String) async throws
    -> (SQLiteStorage, CorpusContentEngine, CorpusDocumentStore, Int64, PassHookRecord) {
    let storage = try makeScratchStorage()
    let engine = try await CorpusContentEngine(
        standaloneOn: storage, models: [.randomIndexing(provider: RandomIndexingProvider())])
    let documents = CorpusDocumentStore(storage: storage)
    for (id, text) in [("a", "harbour ferry lantern tide anchor vessel quay water"),
                       ("b", "copper forest mountain trail river valley meadow sky"),
                       ("c", "harbour ferry sail wind vessel ocean shore")] {
        try await documents.put(text, id: id, now: now)
    }
    try await engine.reindex(now: now)
    let generation = try await engine.vectorStore.servingGeneration(for: model)
    let record = PassHookRecord()
    await engine._setBeforeReindexPublish { await record.hook() }
    return (storage, engine, documents, generation, record)
}
