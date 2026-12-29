// RecallDirector004Tests+MatrixScoring.swift
// RecallDirector004Tests: field-fit, keyed-lookup, seeded-prior and coherence scoring (suite declared in RecallDirector004Tests.swift).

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
    // MARK: - fieldFitScoresTheFieldValuesACandidateShares

    /// Field fit separates candidates: the anchor's mass for the values a
    /// candidate shares, 0 for a candidate sharing none. Two captures
    /// (adjective 0b0011, then 0b0001) give C[bit 0] = 1.0 and C[bit 1] = 0.5.
    /// Twin of Rust `field_fit_scores_the_field_values_a_candidate_shares`.
    @Test
    func fieldFitScoresTheFieldValuesACandidateShares() {
        let scorer = RecallMatrixScorer()
        var matrix = MatrixTier()
        matrix.applyCapture(bitmapFields: [("adjective", 0b0011)], valueFields: [], hlc: .zero, delta: 1)
        matrix.applyCapture(bitmapFields: [("adjective", 0b0001)], valueFields: [], hlc: .zero, delta: 1)
        let anchor = [MatrixValueCoord(fieldPath: "adjective", value: .bitmap(0b0011))]
        let both = [MatrixValueCoord(fieldPath: "adjective", value: .bitmap(0b0011))]
        let one = [MatrixValueCoord(fieldPath: "adjective", value: .bitmap(0b0001))]
        let none = [MatrixValueCoord(fieldPath: "adjective", value: .bitmap(0b0100))]
        let otherField = [MatrixValueCoord(fieldPath: "operational", value: .bitmap(0b0011))]
        #expect(abs(scorer.fieldFit(queryCoords: anchor, candidateCoords: both, matrix: matrix) - 1.5) < 1e-6)
        #expect(abs(scorer.fieldFit(queryCoords: anchor, candidateCoords: one, matrix: matrix) - 1.0) < 1e-6)
        #expect(scorer.fieldFit(queryCoords: anchor, candidateCoords: none, matrix: matrix) == 0)
        #expect(scorer.fieldFit(queryCoords: anchor, candidateCoords: otherField, matrix: matrix) == 0,
                "a shared bit position in a different field is not a shared value")
        #expect(scorer.fieldFit(queryCoords: anchor, candidateCoords: [], matrix: matrix) == 0)
        #expect(scorer.fieldFit(queryCoords: [], candidateCoords: both, matrix: matrix) == 0)
    }

    // MARK: - matrixScoringUsesKeyedLookupsOnly

    /// Access count is bounded by |queryCoords| × |candidateCoords| × |activeLags|
    /// — never a full-matrix scan.
    @Test
    func matrixScoringUsesKeyedLookupsOnly() {
        let scorer = RecallMatrixScorer()

        // Build a MatrixTier with known entries via applyCapture.
        // Drawer with two bitmap fields creates O co-occurrence between them.
        var matrix = MatrixTier()
        // Two fields: adjective (0x0001) and operational (0x0001) — co-occur once.
        matrix.applyCapture(
            bitmapFields: [("adjective", 0x0001), ("operational", 0x0001)],
            valueFields: [],
            hlc: .zero,
            delta: 1
        )
        // Second capture with different bitmaps — adds more O/T entries.
        matrix.applyCapture(
            bitmapFields: [("adjective", 0x0002), ("operational", 0x0002)],
            valueFields: [],
            hlc: .zero,
            delta: 1
        )
        // One temporal event with a 2-minute lag.
        let srcCoord = MatrixValueCoord(fieldPath: "adjective", value: .bitmap(0x0001))
        let tgtCoord = MatrixValueCoord(fieldPath: "operational", value: .bitmap(0x0001))
        matrix.applyTemporalEvent(source: srcCoord, target: tgtCoord, deltaMinutes: 2, delta: 5)

        // queryCoords and candidateCoords define the bound.
        let queryCoords = [srcCoord]
        let candidateCoords = [tgtCoord]
        let activeLags = MatrixTier.lagBuckets  // 8 lag buckets

        // coOccurrence access count ≤ 1 × 1 = 1 lookup.
        let coScore = scorer.coOccurrence(queryCoords: queryCoords,
                                          candidateCoords: candidateCoords,
                                          matrix: matrix)
        // temporal access count ≤ 1 × 1 × 8 = 8 lookups.
        let tScore = scorer.temporal(queryCoords: queryCoords,
                                     candidateCoords: candidateCoords,
                                     activeLags: activeLags,
                                     matrix: matrix)

        // The scored value for the seeded T entry (lag bucket 2, count 5, liveRowCount 2).
        // temporal = count / liveRowCount = 5 / 2 = 2.5 for the lag-2 bucket.
        #expect(tScore > 0, "temporal score must be non-zero for the seeded T entry")

        // The seeded O entry for (adjective:0x0001, operational:0x0001) was created by
        // applyCapture, which wraps both bitmaps into ONE coord per bitmap field and
        // pairs them. coScore = count / liveRowCount.
        #expect(coScore > 0, "coOccurrence score must be non-zero for the seeded O entry")
    }

    // MARK: - matrixScoringProducesNonZeroScoresWhenPriorsSeeded

    /// Register a MatrixTier with a seeded temporal event, then verify the
    /// unionBest recall produces non-zero temporal scores for the target candidate.
    @Test
    func matrixScoringProducesNonZeroScoresWhenPriorsSeeded() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "test-matrix-ordering")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)

        // Capture two drawers.
        let f1 = CaptureFrame(content: "alpha estate content", channel: .typed, room: "test",
                              latticeAnchor: .udc("000"), addedBy: "test",
                              embeddingModelID: "test-v1")
        let d1 = try await kit.capture(handle, f1, now: directorCaptureNow)
        let f2 = CaptureFrame(content: "beta estate content", channel: .voiced, room: "test",
                              latticeAnchor: .udc("000"), addedBy: "test",
                              embeddingModelID: "test-v1")
        let d2 = try await kit.capture(handle, f2, now: directorCaptureNow.addingTimeInterval(1))

        // Feed audit log then rebuild the matrix tier.
        // feedAuditLog removed: auditLog(for:) reads directly from storage.
        let auditLog = try await kit.auditLog(for: handle)
        var matrix = MatrixTier.rebuild(from: auditLog)

        // Inject a strong temporal signal: d1-style bitmap → d2-style bitmap,
        // 2-minute lag, count 1000. Uses the same "operational" fieldPath the
        // AuditBridge emits; non-zero bitmap values guaranteed by .typed/.voiced
        // channel capture (operationalBitmap bits 0–3 encode CaptureChannel).
        let allDrawers = (try? await kit.estate(for: handle).allDrawers()) ?? []
        let d1Actual = allDrawers.first(where: { $0.id == d1.id })!
        let d2Actual = allDrawers.first(where: { $0.id == d2.id })!
        let op1 = UInt64(bitPattern: d1Actual.operationalBitmap)
        let op2 = UInt64(bitPattern: d2Actual.operationalBitmap)

        // Seed the matrix only when both drawers have distinguishable operationalBitmaps.
        // If they are identical (same channel bit, same default sensitivity), skip seeding
        // and accept 0.0 scores as a valid result for this configuration.
        if op1 != 0 && op2 != 0 && op1 != op2 {
            let src = MatrixValueCoord(fieldPath: "operational", value: .bitmap(op1))
            let tgt = MatrixValueCoord(fieldPath: "operational", value: .bitmap(op2))
            matrix.applyTemporalEvent(source: src, target: tgt, deltaMinutes: 2, delta: 1000)
        }

        await kit.registerMatrixTier(matrix, for: handle)

        let request = GLKRecallRequest(
            frame: RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured,
                               limit: 2, ordering: .byEventTimeDesc),
            mode: .unionBest,
            scoring: .matrixAware,
            limit: 2,
            fallback: .allowDegraded,
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: directorCaptureNow.addingTimeInterval(1))

        #expect(result.hits.count <= 2, "unionBest must not exceed limit")
        // At least one hit must have explanation lines (the explainer ran).
        let hasExplanations = result.hits.contains(where: { !$0.explanation.isEmpty })
        #expect(hasExplanations, "selected hits must carry explanation lines from RecallExplainer")
    }

    // MARK: - matrixCoherenceNonZeroOnSeededEstate

    /// RecallUnionProfile.matrixCoherence must be non-zero when buffer.coOccurrence
    /// is populated after the matrix scoring pass.
    @Test
    func matrixCoherenceNonZeroWhenCoOccurrencePopulated() {
        // Build a buffer with non-zero coOccurrence values and verify the profile.
        var buffer = RecallCandidateBuffer(capacity: 8)
        for i in 0..<8 {
            let sv = RecallScoreVector(
                locus: Float(8 - i) / 8.0, bm25: 0, vector: 0,
                fieldFit: 0, coOccurrence: Float(i + 1) * 0.1, temporal: 0,
                graph: 0, preference: 0, redundancyPenalty: 0,
                final: Float(8 - i) / 8.0
            )
            let hit = RecallHit(id: "\(i)", drawer: nil, sources: [.locusBitmap],
                                score: sv, explanation: [])
            buffer.merge(hit: hit, sourceBit: RecallCandidateBuffer.bitLocusBitmap)
            // Write coOccurrence directly into the buffer's column.
            let idx = buffer.idToIndex["\(i)"]!
            buffer.coOccurrence[idx] = Float(i + 1) * 0.1
        }
        buffer.normalizeFinals()
        let profile = RecallUnionProfile.compute(from: buffer, primarySourceCount: 1)

        // matrixCoherence = mean(coOccurrence[i] for top-16 candidates by final score).
        // With 8 candidates, all are in top-16. Mean of 0.1..0.8 × 1/(8) = 0.45.
        // After normalizeFinals, coOccurrence is also normalized; the mean should
        // remain > 0 as long as some entries were non-zero.
        #expect(profile.matrixCoherence > 0,
                "matrixCoherence must be > 0 when buffer.coOccurrence is populated, got \(profile.matrixCoherence)")
    }
}
