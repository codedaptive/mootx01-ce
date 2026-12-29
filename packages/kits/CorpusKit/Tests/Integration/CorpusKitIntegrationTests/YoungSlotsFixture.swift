import CorpusKitProviders
import Foundation
import PersistenceKitSQLite
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

/// A random-indexing slot and an lsa slot, built fresh on every read: each engine gets its own providers.
private var riAndLsaModels: [EmbeddingModel] {
    [.randomIndexing(provider: RandomIndexingProvider()), .lsa(provider: LsaProvider())]
}

func stableAndYoungFixture(now: Date, interruptStable: Bool = false) async throws
    -> (SQLiteStorage, CorpusContentEngine, CorpusDocumentStore) {
    let storage = try makeScratchStorage()
    let documents = CorpusDocumentStore(storage: storage)
    let both = try await CorpusContentEngine(standaloneOn: storage, models: riAndLsaModels)
    for i in 0..<3 {
        try await documents.put("harbour lantern river orchard initial\(i)", id: "initial-\(i)", now: now)
    }
    try await both.reindex(now: now)
    let stable = try await CorpusContentEngine(
        standaloneOn: storage, models: [.randomIndexing(provider: RandomIndexingProvider())])
    for i in 0..<47 {
        try await documents.put("forest meadow mountain river extra\(i)", id: "extra-\(i)", now: now)
    }
    try await stable.reindex(now: now)
    if interruptStable {
        await stable._armReindexKillBeforePublish()
        try await stable.reindex(now: now)
        try #require(try await stable.vectorStore.buildingShadowGenerations()["random-indexing-v1"] != nil)
    }
    let engine = try await CorpusContentEngine(standaloneOn: storage, models: riAndLsaModels)
    return (storage, engine, documents)
}

private func openYoungFixtureEngine(
    storage: SQLiteStorage, indexUnit: CorpusIndexUnitPolicy, models: [EmbeddingModel]
) async throws -> CorpusContentEngine {
    #if CORPUSKIT_STANDALONE_PASSAGES
    return try await CorpusContentEngine(standaloneOn: storage, indexUnit: indexUnit, models: models)
    #else
    return try await CorpusContentEngine(standaloneOn: storage, models: models)
    #endif
}

func grownYoungWithUntrainedFixture(now: Date, indexUnit: CorpusIndexUnitPolicy) async throws
    -> (SQLiteStorage, CorpusContentEngine, CorpusDocumentStore) {
    let storage = try makeScratchStorage()
    let documents = CorpusDocumentStore(storage: storage)
    let young = try await openYoungFixtureEngine(
        storage: storage, indexUnit: indexUnit, models: [.randomIndexing(provider: RandomIndexingProvider())])
    for i in 0..<3 {
        try await documents.put("harbour lantern river orchard initial\(i)", id: "initial-\(i)", now: now)
    }
    try await young.reindex(now: now)
    let other = try await openYoungFixtureEngine(storage: storage, indexUnit: indexUnit, models: [.default])
    try await documents.put("forest mountain river meadow extra", id: "extra", now: now)
    try #require(try await other.indexContent(id: "extra", now: now))
    let engine = try await openYoungFixtureEngine(storage: storage, indexUnit: indexUnit, models: riAndLsaModels)
    let bases = BasisStore(storage: storage)
    try #require(try await bases.trainedChunkCount(modelID: "random-indexing-v1", modelVersion: "1.1.0") == 3)
    try #require(try await bases.load(modelID: "lsa-v1", modelVersion: "1.1.0") == nil)
    return (storage, engine, documents)
}

/// An attached whole-content engine over `storage` with the random-indexing and lsa slots, reading
/// `source`. Twin of Rust's `integration/setup.rs` `open_attached_both`.
func openAttachedBoth(_ storage: SQLiteStorage, source: CorpusDocumentStore) async throws -> CorpusContentEngine {
    try await CorpusContentEngine(
        storage: storage, configuration: CorpusContentConfiguration(mode: .attached, indexUnit: .wholeContent),
        source: source, models: riAndLsaModels)
}
