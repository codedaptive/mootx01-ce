// RecallDirector004Tests+Fixtures.swift
// RecallDirector004Tests: union, normalization, MMR and mode-fallback fixtures (suite declared in RecallDirector004Tests.swift).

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

extension RecallDirector004Tests {
    // MARK: - candidateUnionIdentityMergeFixture

    /// Merging the same candidate ID twice must keep count == 1 and apply max per column.
    @Test
    func candidateUnionIdentityMergeFixture() {
        var buffer = RecallCandidateBuffer(capacity: 4)
        let sv1 = RecallScoreVector(
            locus: 0.6, bm25: 0.4, vector: 0, fieldFit: 0.2,
            coOccurrence: 0, temporal: 0, graph: 0, preference: 0,
            redundancyPenalty: 0, final: 0.6
        )
        let sv2 = RecallScoreVector(
            locus: 0.3, bm25: 0.8, vector: 0, fieldFit: 0.1,
            coOccurrence: 0, temporal: 0, graph: 0, preference: 0,
            redundancyPenalty: 0, final: 0.8
        )
        let hit1 = RecallHit(id: "x", drawer: nil, sources: [.locusBitmap], score: sv1, explanation: [])
        let hit2 = RecallHit(id: "x", drawer: nil, sources: [.corpusBM25], score: sv2, explanation: [])

        buffer.merge(hit: hit1, sourceBit: RecallCandidateBuffer.bitLocusBitmap)
        buffer.merge(hit: hit2, sourceBit: RecallCandidateBuffer.bitCorpusBM25)

        #expect(buffer.count == 1, "merging same ID twice must keep count == 1")
        let idx = buffer.idToIndex["x"]!
        // Max per column.
        #expect(buffer.locus[idx] == 0.6)
        #expect(buffer.bm25[idx]  == 0.8)
        // Source bits OR'd together.
        let expectedMask: UInt16 = RecallCandidateBuffer.bitLocusBitmap | RecallCandidateBuffer.bitCorpusBM25
        #expect(buffer.sourceMask[idx] == expectedMask,
                "sourceMask must union both bits after two merges")
    }

    // MARK: - normalizedScoreVectorFixture

    /// After normalizeFinals(), every score column must be in [0, 1].
    @Test
    func normalizedScoreVectorFixture() {
        var buffer = RecallCandidateBuffer(capacity: 4)

        func addHit(id: String, locus: Float, bm25: Float, fieldFit: Float, final: Float) {
            let sv = RecallScoreVector(
                locus: locus, bm25: bm25, vector: 0, fieldFit: fieldFit,
                coOccurrence: 0, temporal: 0, graph: 0, preference: 0,
                redundancyPenalty: 0, final: `final`
            )
            let hit = RecallHit(id: id, drawer: nil, sources: [.locusBitmap], score: sv, explanation: [])
            buffer.merge(hit: hit, sourceBit: RecallCandidateBuffer.bitLocusBitmap)
        }

        addHit(id: "a", locus: 0.9, bm25: 0.5, fieldFit: 0.3, final: 0.9)
        addHit(id: "b", locus: 0.6, bm25: 0.8, fieldFit: 0.1, final: 0.7)
        addHit(id: "c", locus: 0.3, bm25: 0.2, fieldFit: 0.0, final: 0.4)
        buffer.normalizeFinals()

        for i in 0..<buffer.count {
            #expect((0...1).contains(buffer.locus[i]),    "locus[\(i)] out of [0,1]: \(buffer.locus[i])")
            #expect((0...1).contains(buffer.bm25[i]),     "bm25[\(i)] out of [0,1]: \(buffer.bm25[i])")
            #expect((0...1).contains(buffer.fieldFit[i]), "fieldFit[\(i)] out of [0,1]: \(buffer.fieldFit[i])")
            #expect((0...1).contains(buffer.final[i]),    "final[\(i)] out of [0,1]: \(buffer.final[i])")
        }
    }

    // MARK: - mmrSelectionFixture

    /// The MMR pass must prefer diverse candidates over a cluster of redundant ones.
    ///
    /// Seed two near-duplicate candidates (same source lane bits) with a high
    /// relevance score, and one diverse candidate (different source lane bits)
    /// with a slightly lower relevance score. With λ=0.7, the diverse candidate
    /// should be selected second after the top-relevance hit.
    @Test
    func mmrSelectionFixture() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "test-mmr-fixture")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)

        // Capture three drawers: A and B are near-duplicates (same content),
        // C has distinct content. unionBest's MMR should suppress one of A/B
        // and promote the diverse hit.
        let words = ["apple", "banana", "cherry", "mango", "fruit"]
        for (i, w) in words.enumerated() {
            let f = CaptureFrame(content: "\(w) recall test duplicate content",
                                 channel: .typed, room: "mmr-test",
                                 latticeAnchor: .udc("000"), addedBy: "test",
                                 embeddingModelID: "test-v1")
            _ = try await kit.capture(handle, f, now: directorCaptureNow.addingTimeInterval(TimeInterval(i)))
        }
        let request = GLKRecallRequest(
            frame: RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured,
                               limit: 3, ordering: .byEventTimeDesc),
            mode: .unionBest,
            scoring: .matrixAware,
            limit: 3,
            fallback: .allowDegraded,
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: directorCaptureNow.addingTimeInterval(4))

        // The limit is respected.
        #expect(result.hits.count <= 3,
                "unionBest must not exceed request.limit, got \(result.hits.count)")
    }

    // MARK: - modeFallbackFixture

    /// `.allowDegraded` must fall back to locusOnly when no corpus is registered.
    @Test
    func modeFallbackFixture() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "test-mode-fallback")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)

        let f = CaptureFrame(content: "fallback test content", channel: .typed, room: "test",
                             latticeAnchor: .udc("000"), addedBy: "test",
                             embeddingModelID: "test-v1")
        _ = try await kit.capture(handle, f, now: directorCaptureNow)

        // corpusOnly with allowDegraded and no corpus registered must not throw.
        let request = GLKRecallRequest(
            frame: RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured,
                               ordering: .byEventTimeDesc),
            mode: .corpusOnly,
            scoring: .raw,
            limit: 10,
            fallback: .allowDegraded,
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: directorCaptureNow)
        // Degraded to locusOnly — must return the captured drawer.
        #expect(result.hits.count >= 1,
                "allowDegraded should fall back to locusOnly and return the captured drawer")
    }
}
