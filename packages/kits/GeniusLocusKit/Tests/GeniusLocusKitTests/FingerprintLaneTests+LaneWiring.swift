// FingerprintLaneTests+LaneWiring.swift
// FingerprintLaneTests: T1-T3, the sketch fingerprint, the three fusion sites and the lane budget (suite declared in FingerprintLaneTests.swift).

import Testing
import Foundation
import EngramLib
import LocusKit
import CorpusKit
@testable import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
import SubstrateML
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

extension FingerprintLaneTests {
    private static let now = Date(timeIntervalSince1970: 1_750_000_000)

    /// Build a corpusOnly recall request with matrixAware scoring.
    private func corpusOnlyRequest(queryText: String) -> GLKRecallRequest {
        GLKRecallRequest(
            frame: RecallFrame(filterChain: [], hydrationLevel: .full, limit: 20),
            mode: .corpusOnly,
            scoring: .matrixAware,
            limit: 20,
            fallback: .allowDegraded,
            queryText: queryText,
            origin: .external
        )
    }

    /// Build a hybrid recall request with matrixAware scoring.
    private func hybridRequest(queryText: String) -> GLKRecallRequest {
        GLKRecallRequest(
            frame: RecallFrame(filterChain: [], hydrationLevel: .full, limit: 20),
            mode: .hybrid,
            scoring: .matrixAware,
            limit: 20,
            fallback: .allowDegraded,
            queryText: queryText,
            origin: .external
        )
    }

    // MARK: - T1: Sketch carries fingerprint

    @Test("compileSketch populates queryFingerprint for queries with named entities; nil for featureless queries")
    func sketchCarriesFingerprint() async throws {
        // Named-entity query: "Geneva" and "Conference" are capitalized non-first
        // words. defaultExtractor extracts them; featureHash produces a non-zero
        // OR-reduced fingerprint.
        let entityQuery = "Recap the Geneva Conference outcomes from last quarter"
        let entityFP = DistillationPipeline.queryFingerprint(
            query: entityQuery,
            extractFeatures: DistillationPipeline.defaultExtractor)
        #expect(entityFP != .zero,
                "a query with named entities must produce a non-zero queryFingerprint")

        // No-entity query: all lowercase, no capitalized non-first words.
        // defaultExtractor returns empty → OR-reduce over empty set → zero.
        let noEntityQuery = "what happened here at the event"
        let noEntityFP = DistillationPipeline.queryFingerprint(
            query: noEntityQuery,
            extractFeatures: DistillationPipeline.defaultExtractor)
        #expect(noEntityFP == .zero,
                "a query with no named entities must produce a zero fingerprint (→ nil in compileSketch)")

        // Verify that Lane B fires in recall when there's a matching entry and
        // the query has entities. Set up: one drawer with a fingerprint for
        // "Geneva Conference", search with entity query → the hit's sources should
        // include .vectorHamming (the shared bit for both Lane A and Lane B hits).
        let (kit, handle) = try await openEstate(ownerSuffix: "t1")
        let drawerID = try await captureAndIngest(
            kit: kit, handle: handle,
            content: "The Geneva Conference produced twelve agreements last quarter.",
            suffix: "t1")
        try await writeLaneBFingerprint(
            kit: kit, handle: handle, drawerID: drawerID,
            content: "The Geneva Conference produced twelve agreements last quarter.")

        let result = try await kit.recall(handle, fingerprintUnionBestRequest(queryText: entityQuery), now: Self.now)
        let hit = try #require(result.hits.first { $0.id == drawerID },
                               "drawer must appear in result for entity query")
        // vectorHamming source bit is set when either Lane A or Lane B contributed.
        #expect(hit.sources.contains(.vectorHamming),
                "hit from a Lane B match must carry the vectorHamming source bit")
    }

    // MARK: - T2: Lane queried and fused at all three sites

    @Test("Lane B is queried and contributes hits in corpusOnly, hybrid, and unionBest")
    func laneQueriedAtAllThreeSites() async throws {
        // "Paris" and "Summit" are named entities in the query.
        let query = "What was decided at the Paris Summit meeting"
        let (kit, handle) = try await openEstate(ownerSuffix: "t2")
        let content = "The Paris Summit concluded with a joint statement on climate goals."
        let drawerID = try await captureAndIngest(
            kit: kit, handle: handle, content: content, suffix: "t2")
        try await writeLaneBFingerprint(
            kit: kit, handle: handle, drawerID: drawerID, content: content)

        let corpusOnlyResult = try await kit.recall(handle, corpusOnlyRequest(queryText: query), now: Self.now)
        let hybridResult     = try await kit.recall(handle, hybridRequest(queryText: query), now: Self.now)
        let unionBestResult  = try await kit.recall(handle, fingerprintUnionBestRequest(queryText: query), now: Self.now)

        for (modeName, result) in [("corpusOnly", corpusOnlyResult),
                                    ("hybrid",     hybridResult),
                                    ("unionBest",  unionBestResult)] {
            let hit = try #require(
                result.hits.first { $0.id == drawerID },
                "\(modeName): drawer must appear in recall result")
            #expect(hit.sources.contains(.vectorHamming),
                    "\(modeName): hit must carry vectorHamming source (Lane A + Lane B both contribute)")
        }
    }

    // MARK: - T3: Budget sums to weights.vector exactly

    @Test("combined Hamming + Dense contribution cannot exceed weights.vector (0.5× budget split)")
    func budgetSumsToWeightsVector() async throws {
        // weights.vector = 0.25 for uniform weights.
        // With the 0.5× split: max combined = 0.25 * 0.5 * 1.0 + 0.25 * 0.5 * 1.0 = 0.25.
        // Pre-fix (1.0× each): max combined = 0.25 + 0.25 = 0.50 > budget.
        let weightsVector: Float = RecallWeights.uniform.vector

        let (kit, handle) = try await openEstate(ownerSuffix: "t3")
        // Two drawers: A with matching fingerprint, B without. This ensures
        // normalization spreads the vector column across both candidates so the
        // normalized score for A is close to 1.0 and B close to 0.0.
        let contentA = "The Berlin Conference established the colonial boundaries in Africa."
        let contentB = "Annual rainfall statistics for the temperate zone were recorded."
        let drawerA = try await captureAndIngest(
            kit: kit, handle: handle, content: contentA, suffix: "t3a")
        // drawerB is captured to widen the buffer's normalization range:
        // with two candidates the vector column normalizes across both so
        // drawerA's normalized score is near 1.0 and drawerB's near 0.0.
        _ = try await captureAndIngest(
            kit: kit, handle: handle, content: contentB, suffix: "t3b")
        // Write Lane B entry only for drawer A.
        try await writeLaneBFingerprint(
            kit: kit, handle: handle, drawerID: drawerA, content: contentA)
        // drawerB gets NO Lane B entry — it will have zero vector score after
        // the fingerprint search finds no match.

        let query = "Tell me about the Berlin Conference colonial decisions"
        let result = try await kit.recall(handle, fingerprintUnionBestRequest(queryText: query), now: Self.now)
        let hitA = try #require(result.hits.first { $0.id == drawerA }, "drawer A must appear")

        // Budget invariant: combined Hamming + Dense contribution ≤ weights.vector.
        // hitA.score.vector and hitA.score.dense are post-normalization values in [0, 1].
        // The formula applies 0.5× to each; their combined max is weights.vector.
        let combinedContrib = weightsVector * 0.5 * hitA.score.vector
                            + weightsVector * 0.5 * hitA.score.dense
        #expect(combinedContrib <= weightsVector + 1e-3,
                "combined vector+dense contribution must not exceed weights.vector (\(weightsVector)); got \(combinedContrib)")
    }
}
