// RecallShapeUnionBestTests+Steering.swift
// RecallShapeUnionBestTests: dense exclusion, suppression, leave-one-out, fixed-lane exclusion and nil-shape identity (suite declared in RecallShapeUnionBestTests.swift).

import Testing
import Foundation
import LocusKit
import CorpusKit
import CorpusKitWholeRecordDense
@testable import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

extension RecallShapeUnionBestTests {

    // MARK: - (a) dense-signal exclusion

    /// Excluding the mpnet dense signal (`dense:mpnet-base-v2`=0) removes EXACTLY
    /// that signal's votes from the consensus. The deterministic, normalization-
    /// proof observable is the per-hit dense provenance: with both signals voting,
    /// the consensus hit names BOTH miniLM and mpnet; with mpnet excluded, the
    /// consensus hit names ONLY miniLM — the excluded signal contributed nothing
    /// to the fusion, so it claims no provenance. The consensus among the surviving
    /// signal (miniLM) is unchanged: the drawer still surfaces with dense evidence.
    @Test("excluding one dense signal removes exactly that signal's votes")
    func denseSignalExclusionRemovesItsVotes() async throws {
        let (kit, handle, ids) = try await openTwoProviderEstate(
            [singleContent, consensusContent], owner: "dense-exclude-owner")
        let consensusID = ids[1]

        let full = try await kit.recall(handle, unionBestRRF(query: query), now: testSupportEstateInstant.addingTimeInterval(3_600))
        let excludeMPNet = RecallShape(laneWeights: ["dense:\(Self.mpNetID)": 0.0])
        let excluded = try await kit.recall(
            handle, unionBestRRF(query: query, shape: excludeMPNet), now: testSupportEstateInstant.addingTimeInterval(3_600))

        // Baseline: both dense signals voted for the consensus drawer.
        let fullConsensus = full.hits.first { $0.id == consensusID }
        let fullExpl = (fullConsensus?.explanation ?? []).joined(separator: " | ")
        #expect(fullExpl.contains("vectorDense:\(Self.miniLMID)"),
            "baseline consensus hit must record the miniLM dense signal; got: \(fullExpl)")
        #expect(fullExpl.contains("vectorDense:\(Self.mpNetID)"),
            "baseline consensus hit must record the mpnet dense signal; got: \(fullExpl)")

        // With mpnet excluded, the consensus drawer still surfaces (miniLM ranks it),
        // its provenance names ONLY miniLM, and the mpnet signal is gone entirely —
        // exactly that signal's votes removed, the surviving consensus unchanged.
        let exConsensus = excluded.hits.first { $0.id == consensusID }
        #expect(exConsensus != nil,
            "consensus drawer must still surface via the forwarding miniLM signal")
        let exExpl = (exConsensus?.explanation ?? []).joined(separator: " | ")
        #expect(exExpl.contains("vectorDense:\(Self.miniLMID)"),
            "with mpnet excluded, the surviving miniLM signal must still be named; got: \(exExpl)")
        #expect(!exExpl.contains("vectorDense:\(Self.mpNetID)"),
            "excluding mpnet must remove it from the consensus provenance; got: \(exExpl)")
    }

    // MARK: - (b) dense-signal suppression

    /// Suppressing the mpnet dense signal (`<0`) DEMOTES a drawer it ranks high.
    /// The mpnet-ONLY drawer (the "single" doc — mpnet ranks it, miniLM does not)
    /// is the lever: under neutral fusion mpnet gives it dense mass; under
    /// suppression that mass is SUBTRACTED (its dense `final` goes negative), so its
    /// fused rank is no better than neutral and never better than the consensus
    /// drawer. Distinct from exclusion: the suppressed signal still claims per-hit
    /// provenance because it contributed (negative) mass, where an EXCLUDED signal
    /// would claim none — the two operations produce different output.
    @Test("suppressing a dense signal demotes a drawer it ranks high")
    func denseSignalSuppressionDemotes() async throws {
        let (kit, handle, ids) = try await openTwoProviderEstate(
            [singleContent, consensusContent], owner: "dense-suppress-owner")
        let singleID = ids[0]       // surfaced by mpnet (the suppressed signal)
        let consensusID = ids[1]    // surfaced by both signals

        let neutral = try await kit.recall(handle, unionBestRRF(query: query), now: testSupportEstateInstant.addingTimeInterval(3_600))
        let suppress = RecallShape(laneWeights: ["dense:\(Self.mpNetID)": -1.0])
        let suppressed = try await kit.recall(
            handle, unionBestRRF(query: query, shape: suppress), now: testSupportEstateInstant.addingTimeInterval(3_600))
        let excludeShape = RecallShape(laneWeights: ["dense:\(Self.mpNetID)": 0.0])
        let excluded = try await kit.recall(
            handle, unionBestRRF(query: query, shape: excludeShape), now: testSupportEstateInstant.addingTimeInterval(3_600))

        // Demotion: the mpnet-favoured single drawer must rank no better under
        // suppression than under neutral, and never above the consensus drawer.
        let neutralSingleRank = neutral.hits.firstIndex { $0.id == singleID }
        let suppressedSingleRank = suppressed.hits.firstIndex { $0.id == singleID }
        if let n = neutralSingleRank, let s = suppressedSingleRank {
            #expect(s >= n,
                "suppressing mpnet must not improve the mpnet-favoured drawer's rank; neutral=\(n) suppressed=\(s)")
        }
        if let sIdx = suppressed.hits.firstIndex(where: { $0.id == singleID }),
           let cIdx = suppressed.hits.firstIndex(where: { $0.id == consensusID }) {
            #expect(cIdx <= sIdx,
                "under suppression the consensus drawer (rank \(cIdx)) must rank at/above the suppressed single drawer (rank \(sIdx))")
        }

        // Distinct from exclusion: a suppressed signal still claims provenance
        // (contributed subtracted mass); an excluded signal does not. The two shaped
        // fusions must therefore differ in their per-hit provenance for the single
        // drawer (mpnet present under suppression, absent under exclusion).
        func mpnetInProvenance(_ result: GLKRecallResult, _ id: String) -> Bool {
            (result.hits.first { $0.id == id }?.explanation ?? [])
                .joined(separator: " | ").contains("vectorDense:\(Self.mpNetID)")
        }
        // The single drawer is surfaced only by mpnet: under exclusion it carries no
        // dense provenance; under suppression mpnet is still named (it shaped the hit).
        #expect(!mpnetInProvenance(excluded, singleID),
            "EXCLUDED mpnet must not appear in the single drawer's provenance")
        if suppressed.hits.contains(where: { $0.id == singleID }) {
            #expect(mpnetInProvenance(suppressed, singleID),
                "SUPPRESSED mpnet still contributed mass, so it stays in the single drawer's provenance")
        }
    }

    // MARK: - (c) leave-one-out determinism

    /// Nulling one dense signal must be DETERMINISTIC: running the same nulled
    /// recall twice yields identical ids AND identical fused finals.
    @Test("leave-one-out dense exclusion is deterministic")
    func denseLeaveOneOutDeterministic() async throws {
        let (kit, handle, _) = try await openTwoProviderEstate(
            [singleContent, consensusContent], owner: "dense-loo-owner")
        let nullMPNet = RecallShape(laneWeights: ["dense:\(Self.mpNetID)": 0.0])

        let a = try await kit.recall(handle, unionBestRRF(query: query, shape: nullMPNet), now: testSupportEstateInstant.addingTimeInterval(3_600))
        let b = try await kit.recall(handle, unionBestRRF(query: query, shape: nullMPNet), now: testSupportEstateInstant.addingTimeInterval(3_600))
        #expect(a.hits.map(\.id) == b.hits.map(\.id),
            "leave-one-out dense fusion must produce a deterministic id order")
        for (x, y) in zip(a.hits, b.hits) {
            #expect(x.id == y.id)
            #expect(x.score.final == y.score.final,
                "leave-one-out dense fused finals must be deterministic; \(x.id): a=\(x.score.final) b=\(y.score.final)")
        }
    }

    // MARK: - (d) fixed-lane exclusion in unionBest

    /// Excluding the bm25 fixed lane (`bm25`=0) zeroes bm25's column contribution
    /// in the unionBest weighted-column score. The fused result must differ from
    /// the neutral fusion whenever bm25 contributed mass — proving the fixed-lane
    /// shape weight is live in unionBest, not just in the hybrid/corpusOnly lanes.
    @Test("a fixed-lane exclusion (bm25=0) zeroes its column in unionBest")
    func fixedLaneBM25ExclusionInUnionBest() async throws {
        let (kit, handle, _) = try await openTwoProviderEstate(
            [singleContent, consensusContent], owner: "fixed-exclude-owner")
        // Use matrixAware scoring — that is the unionBest weighted-column path the
        // fixed-lane shape weights compose into.
        func matrixReq(shape: RecallShape?) -> GLKRecallRequest {
            GLKRecallRequest(
                frame: RecallFrame(
                    filterChain: [.unconfirmed],
                    hydrationLevel: .structured,
                    ordering: .byEventTimeDesc),
                mode: .unionBest, scoring: .matrixAware, limit: 10,
                fallback: .failClosed,
                queryText: query, origin: .internal, recallShape: shape)
        }
        let neutral = try await kit.recall(handle, matrixReq(shape: nil), now: testSupportEstateInstant.addingTimeInterval(3_600))
        let excludeBM25 = try await kit.recall(
            handle, matrixReq(shape: RecallShape(laneWeights: ["bm25": 0.0])), now: testSupportEstateInstant.addingTimeInterval(3_600))

        let neutralByID = Dictionary(uniqueKeysWithValues: neutral.hits.map { ($0.id, $0.score.final) })
        var sawChange = false
        for hit in excludeBM25.hits {
            if let before = neutralByID[hit.id], before != hit.score.final { sawChange = true }
        }
        #expect(sawChange || excludeBM25.hits.map(\.id) != neutral.hits.map(\.id),
            "excluding the bm25 column must change the unionBest fused scores or order")
    }

    // MARK: - (e) nil-shape byte-identity (back-compat)

    /// nil shape and an explicit all-ones shape (every lane key 1.0) must produce
    /// BYTE-IDENTICAL unionBest output — ids, order, and fused finals — across both
    /// the matrixAware column path and the dense consensus path. This is the
    /// production back-compat contract for 6b-modifiers-core-2.
    @Test("nil shape and an all-ones shape are byte-identical in unionBest")
    func nilShapeEqualsAllOnesInUnionBest() async throws {
        let (kit, handle, _) = try await openTwoProviderEstate(
            [singleContent, consensusContent], owner: "unionbest-backcompat-owner")
        let onesShape = RecallShape(laneWeights: [
            "locus": 1.0, "bm25": 1.0, "hamming": 1.0, "dense": 1.0,
            "dense:\(Self.miniLMID)": 1.0, "dense:\(Self.mpNetID)": 1.0
        ])
        func matrixReq(shape: RecallShape?) -> GLKRecallRequest {
            GLKRecallRequest(
                frame: RecallFrame(
                    filterChain: [.unconfirmed],
                    hydrationLevel: .structured,
                    ordering: .byEventTimeDesc),
                mode: .unionBest, scoring: .matrixAware, limit: 10,
                fallback: .failClosed,
                queryText: query, origin: .internal, recallShape: shape)
        }

        let nilResult = try await kit.recall(handle, matrixReq(shape: nil), now: testSupportEstateInstant.addingTimeInterval(3_600))
        let onesResult = try await kit.recall(handle, matrixReq(shape: onesShape), now: testSupportEstateInstant.addingTimeInterval(3_600))

        #expect(nilResult.hits.map(\.id) == onesResult.hits.map(\.id),
            "all-ones shape must produce the same unionBest id order as nil shape")
        for (a, b) in zip(nilResult.hits, onesResult.hits) {
            #expect(a.id == b.id)
            #expect(a.score.final == b.score.final,
                "unionBest fused final must be byte-identical at all-ones; \(a.id): nil=\(a.score.final) ones=\(b.score.final)")
            #expect(a.score.dense == b.score.dense,
                "unionBest dense column must be byte-identical at all-ones; \(a.id): nil=\(a.score.dense) ones=\(b.score.dense)")
        }
    }
}
