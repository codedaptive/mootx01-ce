// Gate proof for the LSA lane: after ingest + reindex, floatNearestPerSignal's
// "lsa-v1" entry is a .hits outcome whose first hit is the on-topic drawer and
// whose last is not, so a scrambled LSA ranking fails. The default-ensemble
// composition proof is in DefaultEnsembleCompositionTests.swift.

import CorpusKitTestSupport
import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
@testable import CorpusKit
@testable import CorpusKitWholeRecordDense
import CorpusKitProviders

// MARK: - LSA lane ranks the on-topic drawer first

@Suite("LSA lane floatNearest on scratch estate", .serialized, .scratchDirectory)
struct LSAFloatNearestTests {

    private let now = Date(timeIntervalSince1970: 1_700_000_000)

    private func scratchCorpus() async throws -> Corpus {
        let storage = try makeScratchStorage()
        return try await Corpus(storage: storage, models: [.randomIndexing(provider: RandomIndexingProvider()), .lsa(provider: LsaProvider())])
    }

    /// The LSA lane must rank the on-topic drawer first after two documents
    /// with disjoint vocabulary are ingested and the bases trained. Reads the
    /// "lsa-v1" entry of floatNearestPerSignal(query:limit:) — the public
    /// surface on the Corpus extension in CorpusKitWholeRecordDense — so the
    /// proof is about the LSA signal itself, not the default (RI) slot that
    /// floatNearest serves.
    ///
    /// INTERFACE:3557-3567; twin: default_ensemble_recall_payoff_tests.rs hits_carry_multi_signal_provenance.
    /// INTELLECTUS LOCK: ingest holds shared mode. Exclusive sink-capture tests,
    /// including FloatLaneVocabMissTests, live in CorpusKitTelemetryCaptureTests
    /// and run in a separate process from this target.
    ///
    @Test("LSA lane encodes two drawers and ranks the on-topic one first")
    func lsaLaneEncodesAndReturnsHits() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let corpus = try await scratchCorpus()
            try await corpus.ingest(
                "rocket launch orbit satellite spacecraft mission",
                sourceID: "doc-space", now: now)
            try await corpus.ingest(
                "recipe oven bake bread flour yeast dough",
                sourceID: "doc-cook", now: now)
            // Reindex trains the RI and LSA bases; untrained distributional
            // lanes hold no float rows. The query is drawn from doc-space's
            // vocabulary so the trained basis folds it in (an out-of-vocabulary
            // query has no vector).
            try await corpus.reindex(now: now)

            let perSignal = await corpus.floatNearestPerSignal(query: "rocket orbit", limit: 10)
            #expect(perSignal.map(\.modelID) == ["random-indexing-v1", "lsa-v1"])
            guard let lsa = perSignal.first(where: { $0.modelID == "lsa-v1" }) else {
                Issue.record("the scratch corpus supplies an lsa-v1 signal; got \(perSignal.map(\.modelID))")
                return
            }
            guard case .hits(let results) = lsa.outcome else {
                Issue.record("expected .hits from the LSA lane on the scratch estate, got \(lsa.outcome)")
                return
            }
            let ids = results.map(\.itemID)
            #expect(ids.first == "doc-space",
                    "the LSA lane must rank the on-topic drawer first, got \(ids)")
            #expect(ids.last != "doc-space",
                    "doc-cook must rank below doc-space when both are returned, got \(ids)")
        }
    }
}
