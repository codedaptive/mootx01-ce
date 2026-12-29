// RecallShapeSignedWeightTests+ExclusionAndSuppression.swift
// RecallShapeSignedWeightTests: nil-shape back-compat, lane exclusion and suppression (suite declared in RecallShapeSignedWeightTests.swift).

import Testing
import Foundation
import LocusKit
import CorpusKit
@testable import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

extension RecallShapeSignedWeightTests {
    // MARK: - (a) nil-shape back-compat

    /// An explicit all-1.0 shape and a nil shape must produce IDENTICAL fused
    /// output — ids, order, and `final` scores — proving the signed-weight path
    /// at neutral weights is byte-identical to today's unweighted fusion.
    @Test("nil shape and an all-1.0 shape produce byte-identical fused output")
    func nilShapeEqualsAllOnesShape() async throws {
        let (kit, handle, _) = try await openEstateWithDrawers(
            contents, owner: "backcompat-owner")

        let nilResult = try await kit.recall(handle, hybridRequest(query: "mango fruit recall"), now: testSupportEstateInstant)
        let onesShape = RecallShape(laneWeights: ["locus": 1.0, "bm25": 1.0, "hamming": 1.0])
        let onesResult = try await kit.recall(
            handle, hybridRequest(query: "mango fruit recall", shape: onesShape), now: testSupportEstateInstant)

        let nilIDs = nilResult.hits.map(\.id)
        let onesIDs = onesResult.hits.map(\.id)
        #expect(nilIDs == onesIDs,
            "all-1.0 shape must produce the same id order as nil shape; nil=\(nilIDs) ones=\(onesIDs)")
        for (a, b) in zip(nilResult.hits, onesResult.hits) {
            #expect(a.id == b.id)
            #expect(a.score.final == b.score.final,
                "fused final must be byte-identical at weight 1.0; \(a.id): nil=\(a.score.final) ones=\(b.score.final)")
        }
    }

    // MARK: - (b) exclusion (weight 0)

    /// A lane weighted 0 contributes no votes. An id surfaced ONLY by the excluded
    /// lane must NOT appear; ids also surfaced by another lane survive on that
    /// lane's mass alone. Here we exclude the bm25 lane and confirm the fused set
    /// equals the set fused from locus + hamming only (bm25 dropped).
    @Test("weight 0 drops the excluded lane's votes")
    func weightZeroExcludesLane() async throws {
        let (kit, handle, _) = try await openEstateWithDrawers(
            contents, owner: "exclusion-owner")

        let full = try await kit.recall(handle, hybridRequest(query: "mango fruit recall"), now: testSupportEstateInstant)
        // Exclude bm25 (weight 0). The fused result must differ from full whenever
        // bm25 changed any ranking, and must never include an id whose only source
        // was bm25.
        let exclude = RecallShape(laneWeights: ["bm25": 0.0])
        let excluded = try await kit.recall(
            handle, hybridRequest(query: "mango fruit recall", shape: exclude), now: testSupportEstateInstant)

        // Every excluded-result hit must still be reachable via locus or hamming
        // (i.e. carry a non-bm25 evidence source) — bm25-only candidates dropped.
        for hit in excluded.hits {
            let nonBM25 = hit.sources.contains(.locusBitmap)
                || hit.sources.contains(.vectorHamming)
            #expect(nonBM25,
                "with bm25 excluded, every surviving hit must have a non-bm25 source; \(hit.id) sources=\(hit.sources)")
        }
        // The fused `final` scores must change for at least one shared id when bm25
        // was actually contributing mass (exclusion is observable, not a no-op).
        let fullByID = Dictionary(uniqueKeysWithValues: full.hits.map { ($0.id, $0.score.final) })
        var sawChange = false
        for hit in excluded.hits {
            if let before = fullByID[hit.id], before != hit.score.final { sawChange = true }
        }
        #expect(sawChange || excluded.hits.count != full.hits.count,
            "excluding the bm25 lane must change the fused scores or the surviving set")
    }

    // MARK: - (c) suppression (weight < 0)

    /// A negative lane weight DEMOTES a candidate the lane ranks high. Build a
    /// query where the bm25 lane ranks a specific drawer first, then suppress bm25
    /// (weight < 0) and confirm that drawer's fused rank drops relative to the
    /// neutral fusion. Suppression is distinct from exclusion: the lane's mass is
    /// SUBTRACTED, not merely omitted.
    @Test("negative weight demotes a candidate the lane ranks high")
    func negativeWeightSuppressesLane() async throws {
        let (kit, handle, ids) = try await openEstateWithDrawers(
            contents, owner: "suppression-owner")

        // Query strongly aligned with drawer 0's keywords so bm25 ranks it high.
        let query = "apple mango banana fruit"
        let neutral = try await kit.recall(handle, hybridRequest(query: query), now: testSupportEstateInstant)
        let suppress = RecallShape(laneWeights: ["bm25": -1.0])
        let suppressed = try await kit.recall(
            handle, hybridRequest(query: query, shape: suppress), now: testSupportEstateInstant)

        let target = ids[0]
        let neutralRank = neutral.hits.firstIndex { $0.id == target }
        let suppressedRank = suppressed.hits.firstIndex { $0.id == target }

        // The bm25-favoured drawer must rank no better under suppression, and its
        // fused final must be strictly lower (its bm25 mass was subtracted, not
        // merely zeroed — distinguishing suppression from exclusion).
        if let n = neutralRank, let s = suppressedRank {
            #expect(s >= n,
                "suppressing bm25 must not improve the bm25-favoured drawer's rank; neutral=\(n) suppressed=\(s)")
        }
        let neutralFinal = neutral.hits.first { $0.id == target }?.score.final
        let suppressedFinal = suppressed.hits.first { $0.id == target }?.score.final
        if let nf = neutralFinal, let sf = suppressedFinal {
            #expect(sf < nf,
                "negative bm25 weight must lower the bm25-favoured drawer's fused final; neutral=\(nf) suppressed=\(sf)")
        }
    }

    /// Suppression and exclusion are DISTINCT: a candidate surfaced only by the
    /// targeted lane is DROPPED under exclusion (weight 0) but DEMOTED to negative
    /// mass under suppression (weight < 0). They must not produce the same output.
    @Test("exclusion (w=0) and suppression (w<0) of the same lane differ")
    func exclusionAndSuppressionDiffer() async throws {
        let (kit, handle, _) = try await openEstateWithDrawers(
            contents, owner: "distinct-owner")
        let query = "apple mango banana fruit"
        let excluded = try await kit.recall(
            handle, hybridRequest(query: query, shape: RecallShape(laneWeights: ["bm25": 0.0])), now: testSupportEstateInstant)
        let suppressed = try await kit.recall(
            handle, hybridRequest(query: query, shape: RecallShape(laneWeights: ["bm25": -1.0])), now: testSupportEstateInstant)

        // The two shaped fusions must not be identical in ordering AND scores —
        // subtracting mass (suppression) is a different operation from dropping
        // votes (exclusion).
        let exIDs = excluded.hits.map(\.id)
        let supIDs = suppressed.hits.map(\.id)
        let sameOrder = exIDs == supIDs
        let sameScores = zip(excluded.hits, suppressed.hits)
            .allSatisfy { $0.id == $1.id && $0.score.final == $1.score.final }
        #expect(!(sameOrder && sameScores),
            "exclusion and suppression of the same lane must differ; ex=\(exIDs) sup=\(supIDs)")
    }
}
