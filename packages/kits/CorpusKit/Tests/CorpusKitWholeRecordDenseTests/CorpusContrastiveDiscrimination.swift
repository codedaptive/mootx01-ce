// §7 of the discrimination-signal tests: the contrastive fixture on Corpus.
// The sections and model helpers are described in DiscriminationSignalTests.swift.

import CorpusKitTestSupport
import Foundation
import Testing
import PersistenceKit
@testable import PersistenceKitSQLite
@testable import CorpusKit
@testable import CorpusKitWholeRecordDense
import CorpusKitProviders
import SynapseKit
import EngramLib

// MARK: - §7: Corpus integration — contrastive fixture

@Suite("§7 Corpus — contrastive discrimination signal", .serialized, .scratchDirectory)
struct CorpusContrastiveDiscrimination {

    /// directionalModel() → one-hot 384-d vectors. Identical text → cosine 1.0,
    /// distinct texts → cosine ≈ 0.0. Query text matches winner → high spread.
    @Test("contrastive fixture: floatNearestPerSignalWithDiscrimination returns spread ≥ 0.15")
    func contrastiveFixture() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let storage = try makeScratchStorage()
            let corpus = try await Corpus(storage: storage, model: directionalModel())

            try await corpus.ingest("alpha alpha alpha", sourceID: "winner",      now: testNow)
            try await corpus.ingest("omega omega omega", sourceID: "distractor1", now: testNow)
            try await corpus.ingest("delta delta delta", sourceID: "distractor2", now: testNow)
            try await corpus.ingest("sigma sigma sigma", sourceID: "distractor3", now: testNow)

            let results = await corpus.floatNearestPerSignalWithDiscrimination(
                query: "alpha alpha alpha", limit: 4)
            let first = try #require(results.first)
            guard case .hits = first.outcome else {
                Issue.record("expected .hits outcome; got \(first.outcome)")
                return
            }
            let disc = try #require(first.discrimination,
                "contrastive fixture must produce a non-nil discrimination signal")
            #expect(disc.relativeSpread >= 0.15,
                "contrastive fixture must produce spread ≥ 0.15; got \(disc.relativeSpread)")
        }
    }
}
