// RecallDirectorTests+UnionBest.swift
// RecallDirectorTests: unionBest, candidate buffer and union profile cases (suite declared in RecallDirectorTests.swift).

import Testing
import Foundation
import LocusKit
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
import SubstrateTypes
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

extension RecallDirectorTests {
    // MARK: - 11. unionBest returns hits spanning multiple lanes on seeded estate

    /// On a seeded estate (corpus + vector registered), `unionBest` must return
    /// at least one hit from the locus lane and at least one hit from the
    /// BM25 or vector lane, confirming multi-lane union is active.
    @Test
    func unionBestSelectsMixedBundleWhenEvidenceIsComplementary() async throws {
        let (kit, handle, _) = try await openEstateWithCorpusAndVector()
        let request = GLKRecallRequest(
            frame: recallAllActive(),
            mode: .unionBest,
            scoring: .raw,
            limit: 10,
            fallback: .failClosed,
            queryText: "fruit mango recall",
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: directorCaptureNow.addingTimeInterval(3_600))
        #expect(!result.hits.isEmpty, "unionBest should return at least one hit for seeded estate")
        // The union profile must be populated by unionBest.
        #expect(result.unionProfile != nil, "unionBest result must carry a non-nil unionProfile")
        // Verify that sources across hits include at least two distinct lanes.
        let allSources = result.hits.reduce(into: Set<RecallEvidencePath>()) { $0.formUnion($1.sources) }
        #expect(allSources.count >= 2,
                "unionBest should surface hits from at least 2 evidence lanes, got \(allSources)")
    }

    // MARK: - 12. unionBest penalizes redundant candidates via MMR

    /// MMR must not return the same drawer twice. All returned hit IDs must be
    /// distinct, confirming the MMR deduplication pass is active.
    @Test
    func unionBestPenalizesRedundantCandidates() async throws {
        let (kit, handle, _) = try await openEstateWithCorpusAndVector()
        let request = GLKRecallRequest(
            frame: recallAllActive(),
            mode: .unionBest,
            scoring: .raw,
            limit: 10,
            fallback: .failClosed,
            queryText: "fruit mango recall",
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: directorCaptureNow.addingTimeInterval(3_600))
        let ids = result.hits.map(\.id)
        // All returned IDs must be unique — no duplicates should survive MMR.
        #expect(Set(ids).count == ids.count,
                "unionBest must not return the same candidate twice, got ids: \(ids)")
    }

    // MARK: - 13. unionBest hydration count is <= request.limit

    /// The number of hydrated hits returned by `unionBest` must not exceed
    /// `request.limit`, even when multiple lanes each return `frontierK` candidates.
    @Test
    func unionBestHydrationCountEqualsLimit() async throws {
        let (kit, handle, _) = try await openEstateWithCorpusAndVector()
        let limit = 1
        let request = GLKRecallRequest(
            frame: recallAllActive(),
            mode: .unionBest,
            scoring: .raw,
            limit: limit,
            fallback: .failClosed,
            queryText: "fruit mango recall",
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: directorCaptureNow.addingTimeInterval(3_600))
        #expect(result.hits.count <= limit,
                "unionBest must return ≤ limit hits, got \(result.hits.count) for limit \(limit)")
    }

    // MARK: - 14. RecallCandidateBuffer holds exactly the ids it was sized for

    /// Merging exactly `capacity` distinct hits fills the buffer; merging an
    /// existing ID updates in place without growing count. (A new ID past
    /// capacity is a caller sizing bug the buffer asserts on: the unionBest
    /// fetch sizes it from `RecallPoolAdmission.admittedCount`, covered by
    /// `RecallPoolAdmissionTests`.)
    @Test
    func recallCandidateBufferHoldsExactlyItsSizedIDs() {
        let capacity = 3
        var buffer = RecallCandidateBuffer(capacity: capacity)

        // Helper that builds a minimal RecallHit with a given ID and final score.
        func makeHit(id: String, final: Float) -> RecallHit {
            let sv = RecallScoreVector(
                locus: 0, bm25: 0, vector: final,
                fieldFit: 0, coOccurrence: 0, temporal: 0, graph: 0, preference: 0,
                redundancyPenalty: 0, final: final
            )
            return RecallHit(id: id, drawer: nil, sources: [.vectorHamming],
                             score: sv, explanation: [])
        }

        // Fill the buffer to capacity.
        buffer.merge(hit: makeHit(id: "a", final: 0.9), sourceBit: RecallCandidateBuffer.bitVectorHamming)
        buffer.merge(hit: makeHit(id: "b", final: 0.8), sourceBit: RecallCandidateBuffer.bitVectorHamming)
        buffer.merge(hit: makeHit(id: "c", final: 0.7), sourceBit: RecallCandidateBuffer.bitVectorHamming)
        #expect(buffer.count == capacity, "buffer should be full at capacity \(capacity)")
        #expect(buffer.idToIndex.count == capacity, "idToIndex should have \(capacity) entries")

        // Merge an existing ID with a higher score — must update in-place.
        buffer.merge(hit: makeHit(id: "a", final: 1.0), sourceBit: RecallCandidateBuffer.bitLocusBitmap)
        #expect(buffer.count == capacity, "in-place merge must not change count")
        if let idx = buffer.idToIndex["a"] {
            #expect(buffer.final[idx] >= 0.9, "in-place merge must take max final score for 'a'")
            // The new sourceBit must have been OR'd in.
            #expect(buffer.sourceMask[idx] & RecallCandidateBuffer.bitLocusBitmap != 0,
                    "in-place merge must union sourceMask")
        } else {
            Issue.record("'a' must still be in idToIndex after in-place merge")
        }
    }

    // MARK: - 15. RecallUnionProfile.signalAgreement reflects multi-source candidates

    /// Seed a buffer with 5 hits: 3 with 2 source bits set (multi-lane), 2 with
    /// only 1 source bit (single-lane). signalAgreement should be > 0.5 because
    /// the majority of candidates have 2/2 lanes confirming them.
    @Test
    func recallUnionProfileSignalAgreementCorrect() {
        let capacity = 5
        var buffer = RecallCandidateBuffer(capacity: capacity)

        func makeHit(id: String, score: Float) -> RecallHit {
            let sv = RecallScoreVector(
                locus: score, bm25: score, vector: 0,
                fieldFit: 0, coOccurrence: 0, temporal: 0, graph: 0, preference: 0,
                redundancyPenalty: 0, final: score
            )
            return RecallHit(id: id, drawer: nil, sources: [.locusBitmap, .corpusBM25],
                             score: sv, explanation: [])
        }

        func makeSingleHit(id: String, score: Float) -> RecallHit {
            let sv = RecallScoreVector(
                locus: score, bm25: 0, vector: 0,
                fieldFit: 0, coOccurrence: 0, temporal: 0, graph: 0, preference: 0,
                redundancyPenalty: 0, final: score
            )
            return RecallHit(id: id, drawer: nil, sources: [.locusBitmap],
                             score: sv, explanation: [])
        }

        // 3 hits with 2 source bits (bitLocusBitmap | bitCorpusBM25).
        let twoLaneBit: UInt16 = RecallCandidateBuffer.bitLocusBitmap | RecallCandidateBuffer.bitCorpusBM25
        buffer.merge(hit: makeHit(id: "a", score: 0.9), sourceBit: twoLaneBit)
        buffer.merge(hit: makeHit(id: "b", score: 0.8), sourceBit: twoLaneBit)
        buffer.merge(hit: makeHit(id: "c", score: 0.7), sourceBit: twoLaneBit)
        // 2 hits with 1 source bit only.
        buffer.merge(hit: makeSingleHit(id: "d", score: 0.5), sourceBit: RecallCandidateBuffer.bitLocusBitmap)
        buffer.merge(hit: makeSingleHit(id: "e", score: 0.4), sourceBit: RecallCandidateBuffer.bitLocusBitmap)

        buffer.normalizeFinals()

        // primarySourceCount = 2 (locus + BM25 lanes contributed).
        let profile = RecallUnionProfile.compute(from: buffer, primarySourceCount: 2)

        // 3 candidates have popcount 2/2 = 1.0 agreement; 2 have 1/2 = 0.5.
        // Mean = (3×1.0 + 2×0.5) / 5 = 4.0 / 5 = 0.8 > 0.5.
        #expect(profile.signalAgreement > 0.5,
                "signalAgreement should be > 0.5 when majority of candidates are multi-lane, got \(profile.signalAgreement)")
    }
}
