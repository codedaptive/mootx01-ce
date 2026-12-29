// ContentEngineScoreSubSpansTests fixtures: the helpers, fakes and fixtures its test files share.

import CorpusKitTestSupport
import Foundation
import Testing
import PersistenceKit
@testable import PersistenceKitSQLite
@testable import CorpusKit
import CorpusKitProviders
import SynapseKit
import EngramLib

extension ContentEngineScoreSubSpansTests {
    /// Creates a standalone CorpusContentEngine backed by a CorpusDocumentStore,
    /// using `directionalModel()` for the embedding provider. The engine's
    /// `scoreSubSpans` delegates to SubSpanScoring.score() through
    /// `slots[0].provider`, which is the model's EmbeddingProvider.
    ///
    /// `directionalModel()` maps texts to one-hot 384-d vectors by Unicode-scalar-sum
    /// mod 384. Used in §6a to verify engine delegation, not to reproduce the
    /// rescue scenario (the rescue is demonstrated with FirstTokenRoutingProvider).
    func directionalModel() -> EmbeddingModel {
        .lsa(provider: SubSpanRangesTests.DirectionalFloatProvider())
    }

    func makeEngine(
        model: EmbeddingModel
    ) async throws -> (CorpusContentEngine, CorpusDocumentStore) {
        let storage = try makeScratchStorage()
        let config = try CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent)
        let store = CorpusDocumentStore(storage: storage)
        let engine = try await CorpusContentEngine(
            storage: storage, configuration: config, source: store, models: [model])
        return (engine, store)
    }
}
