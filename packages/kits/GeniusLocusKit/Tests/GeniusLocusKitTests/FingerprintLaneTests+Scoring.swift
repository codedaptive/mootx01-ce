// FingerprintLaneTests+Scoring.swift
// FingerprintLaneTests: T4-T5, contrastive fingerprint rescue and the dark-lane no-penalty case (suite declared in FingerprintLaneTests.swift).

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

    /// Float provider that returns the same constant 384-d vector for every
    /// non-empty input — used in T4 to saturate the dense lane so it carries
    /// zero discrimination. When all texts map to the same vector, cosine
    /// similarity is 1.0 for every (query, document) pair and the dense lane
    /// contributes no ranking signal, leaving Lane B as the sole tiebreaker.
    private struct ConstantFloatProvider: EmbeddingProvider, @unchecked Sendable {
        let modelID = "test-constant-v1"
        let modelVersion = "1.0.0"
        let value: Float

        func embed(_ text: String) async throws -> Engram { .zero }

        func embedFloat(_ text: String) async throws -> [Float] {
            guard !text.isEmpty else { return [] }
            return Array(repeating: value, count: 384)
        }
    }

    // MARK: - T4: Contrastive fingerprint rescue

    @Test("fingerprint Lane B rescues a matching drawer when the dense lane is saturated")
    func fingerprintRescuesRankWithSaturatedDense() async throws {
        // Setup: saturated dense lane (identical embeddings, zero discrimination).
        // Drawer A: about "Tokyo Treaty" — matching fingerprint for the query.
        // Drawer B: about an unrelated topic — no fingerprint match for query.
        // Expected: drawer A ranks above drawer B because Lane B provides the
        // only contrastive signal when dense discrimination is zero.
        // Saturated dense: ALL content returns the SAME vector; zero discrimination.
        // Rankings can only be determined by Lane B (structural fingerprint).
        let (kit, handle) = try await openEstate(
            ownerSuffix: "t4",
            provider: ConstantFloatProvider(value: 0.5)
        )

        let contentA = "The Tokyo Treaty governs maritime navigation in the Pacific region."
        let contentB = "Quarterly harvest data was compiled for the agricultural review."
        let drawerA = try await captureAndIngest(
            kit: kit, handle: handle, content: contentA, suffix: "t4a")
        let drawerB = try await captureAndIngest(
            kit: kit, handle: handle, content: contentB, suffix: "t4b")

        // Write Lane B fingerprint ONLY for drawer A. The fingerprint will contain
        // the feature hash for "Tokyo" and "Treaty" (non-first capitalized words).
        try await writeLaneBFingerprint(
            kit: kit, handle: handle, drawerID: drawerA, content: contentA)
        // drawerB gets no Lane B entry — it is absent from the fingerprint lane.

        // Query contains "Tokyo" and "Treaty" — these will produce a non-nil
        // queryFingerprint that closely matches drawer A's fingerprint.
        let query = "What does the Tokyo Treaty say about Pacific shipping?"
        let result = try await kit.recall(handle, fingerprintUnionBestRequest(queryText: query), now: Self.now)

        // Drawer A must rank above drawer B: the only discriminating signal is
        // Lane B (dense is saturated — identical for both drawers).
        let indexA = result.hits.firstIndex { $0.id == drawerA }
        let indexB = result.hits.firstIndex { $0.id == drawerB }
        let iA = try #require(indexA, "drawer A must appear in result")
        let iB = try #require(indexB, "drawer B must appear in result")
        #expect(iA < iB,
                "drawer A (fingerprint match) must rank above drawer B (no match) when dense is saturated; got A at \(iA), B at \(iB)")
    }

    // MARK: - T5: Dark-lane no-penalty

    @Test("absent Lane B entries produce no score penalty — dark lane contributes zero, never negative")
    func darkLaneNoPenalty() async throws {
        // Dark lane: estate has ONE drawer, NO distillation entries in VectorStore.
        // The Lane B search returns no candidates — zero contribution.
        // Compare two searches:
        //   (a) entity query → queryFingerprint is non-nil → Lane B search fires
        //                      but returns empty → zero contribution
        //   (b) non-entity query → queryFingerprint is nil → Lane B search skipped
        // Both should return the same drawer with comparable scores. Specifically,
        // the entity query must NOT produce a lower score than the non-entity query:
        // Lane B being dark must not penalize the entity query.
        let (kit, handle) = try await openEstate(ownerSuffix: "t5")
        let content = "The system reported stable throughput across all regions."
        let drawerID = try await captureAndIngest(
            kit: kit, handle: handle, content: content, suffix: "t5")
        // Deliberately NOT writing a Lane B entry for the drawer.

        let entityQuery    = "What about the Geneva Conference throughput report?"
        let nonEntityQuery = "system throughput stability across regions"

        let entityResult    = try await kit.recall(handle, fingerprintUnionBestRequest(queryText: entityQuery), now: Self.now)
        let nonEntityResult = try await kit.recall(handle, fingerprintUnionBestRequest(queryText: nonEntityQuery), now: Self.now)

        let entityHit    = try #require(entityResult.hits.first    { $0.id == drawerID },
                                        "drawer must appear in entity-query result")
        let nonEntityHit = try #require(nonEntityResult.hits.first { $0.id == drawerID },
                                        "drawer must appear in non-entity-query result")

        // Dark-lane safety: the entity query must not score LOWER than the non-entity
        // query for the same drawer. Lane B contributes zero (no entries), and
        // queryFingerprint being non-nil vs nil only changes whether the empty
        // search fires — no candidate is added, so no penalty can occur.
        // A 0.05 tolerance covers BM25 token variation between queries.
        #expect(entityHit.score.final >= nonEntityHit.score.final - 0.05,
                "entity query must not score lower than non-entity query on the same drawer (dark-lane safety); entity=\(entityHit.score.final), nonEntity=\(nonEntityHit.score.final)")
    }
}
