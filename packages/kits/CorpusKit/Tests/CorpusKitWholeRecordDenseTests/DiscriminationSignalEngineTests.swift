// §5 of the discrimination-signal tests: the contrastive fixture on CorpusContentEngine.
// §6-§8 are in ContentEngineSaturatedDiscrimination.swift, CorpusContrastiveDiscrimination.swift
// and CorpusSaturatedDiscrimination.swift; §1 and the shared description are in
// DiscriminationSignalTests.swift, and §2-§4 are in DiscriminationSignalSaturatedHelper.swift,
// DiscriminationSignalContrastiveHelper.swift and DiscriminationSignalSingleHit.swift.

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

// MARK: - §5: CorpusContentEngine integration — contrastive fixture

@Suite("§5 CorpusContentEngine — contrastive discrimination signal", .serialized, .scratchDirectory)
struct ContentEngineContrastiveDiscrimination {

    /// directionalModel() maps texts to one-hot 384-d vectors by the FNV-1a hash
    /// of the UTF-8 bytes mod 384. The query and "winner" document share identical
    /// text → same hash → same one-hot slot → cosine 1.0. The three distractor
    /// texts differ → orthogonal slots → cosine ≈ 0.0. Spread must be ≥ 0.15.
    @Test("contrastive fixture: floatNearestPerSignalWithDiscrimination returns spread ≥ 0.15")
    func contrastiveFixture() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let (engine, store) = try await makeEngine(model: directionalModel())

            // "winner" and distractor texts must produce distinct one-hot slots.
            // Repeated-word texts maximise token-sum separation.
            _ = try await store.put("alpha alpha alpha", id: "winner",      now: testNow)
            _ = try await store.put("omega omega omega", id: "distractor1", now: testNow)
            _ = try await store.put("delta delta delta", id: "distractor2", now: testNow)
            _ = try await store.put("sigma sigma sigma", id: "distractor3", now: testNow)
            try await engine.indexContent(id: "winner",      now: testNow)
            try await engine.indexContent(id: "distractor1", now: testNow)
            try await engine.indexContent(id: "distractor2", now: testNow)
            try await engine.indexContent(id: "distractor3", now: testNow)

            // Query text is identical to the winner document: same token sum →
            // cosine 1.0 for winner, cosine ≈ 0.0 for distractors.
            let results = await engine.floatNearestPerSignalWithDiscrimination(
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
