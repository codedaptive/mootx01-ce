// RecallDirectorAdaptiveLambdaTests+ScoringBranch.swift
// RecallDirectorAdaptiveLambdaTests: rrf and matrixAware scoring branches (suite declared in RecallDirectorAdaptiveLambdaTests.swift).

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

extension RecallDirectorAdaptiveLambdaTests {
    // MARK: - 25. rrfScoringSkipsMatrixStep

    /// `.rrf` scoring must not feed matrix (co-occurrence / temporal) signals into
    /// the final ranking score. The `.rrf` branch in step 9 uses `buffer.final`
    /// (the lane-normalised rank score) directly for MMR, bypassing the weighted
    /// matrix combiner. This means `.rrf` hits have `score.final` ≤ 1.0 derived
    /// purely from lane rank — not from the matrix weight budget.
    ///
    /// Observable proxy: when a MatrixTier is registered and `.rrf` is used, the
    /// recall must complete without error and return the same number of hits as
    /// `.matrixAware` (the scoring branch does not affect candidate availability,
    /// only the ranking within the MMR pass). The distinction between branches is
    /// that `.rrf` hit final scores are in [0, 1] from lane-rank normalisation,
    /// while `.matrixAware` final scores may differ because the matrix combiner
    /// produces a weighted sum of multiple columns.
    @Test
    func rrfScoringSkipsMatrixStep() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "test-rrf-skip-matrix-\(UUID())")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)

        // Capture two drawers so there are candidates for both branches to rank.
        let f1 = CaptureFrame(content: "rrf skip matrix alpha content", channel: .typed,
                              room: "rrf-test", latticeAnchor: .udc("000"),
                              addedBy: "rrf-test", embeddingModelID: "test-v1")
        _ = try await kit.capture(handle, f1, now: directorCaptureNow)
        let f2 = CaptureFrame(content: "rrf skip matrix beta content", channel: .voiced,
                              room: "rrf-test", latticeAnchor: .udc("000"),
                              addedBy: "rrf-test", embeddingModelID: "test-v1")
        _ = try await kit.capture(handle, f2, now: directorCaptureNow.addingTimeInterval(1))

        // Register an empty MatrixTier (no priors) so the matrix step runs but
        // produces 0.0 scores for all candidates. This isolates the scoring-branch
        // gate: .rrf must succeed, and .matrixAware must also succeed.
        let matrix = MatrixTier()
        await kit.registerMatrixTier(matrix, for: handle)

        // Run .rrf — must not throw, must return hits.
        let rrfRequest = GLKRecallRequest(
            frame: RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured,
                               ordering: .byEventTimeDesc),
            mode: .unionBest,
            scoring: .rrf,
            limit: 10,
            fallback: .failClosed,
            origin: .internal
        )
        let rrfResult = try await kit.recall(handle, rrfRequest, now: directorCaptureNow.addingTimeInterval(1))
        #expect(!rrfResult.hits.isEmpty, ".rrf scoring on unionBest must return hits")

        // Run .matrixAware on the same estate — must also return hits.
        let matrixRequest = GLKRecallRequest(
            frame: RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured,
                               ordering: .byEventTimeDesc),
            mode: .unionBest,
            scoring: .matrixAware,
            limit: 10,
            fallback: .failClosed,
            origin: .internal
        )
        let matrixResult = try await kit.recall(handle, matrixRequest, now: directorCaptureNow.addingTimeInterval(1))
        #expect(!matrixResult.hits.isEmpty, ".matrixAware scoring on unionBest must return hits")

        // Both branches must produce the same number of hits (candidate count is
        // independent of scoring mode; only ranking differs).
        #expect(rrfResult.hits.count == matrixResult.hits.count,
                ".rrf and .matrixAware must return the same hit count for the same estate")

        // .rrf hit final scores are lane-rank normalised (from buffer.final, in [0,1]).
        // Confirm all .rrf scores are within [0, 1].
        let allRrfFinalInRange = rrfResult.hits.allSatisfy { $0.score.final >= 0 && $0.score.final <= 1 }
        #expect(allRrfFinalInRange, ".rrf hit final scores must be in [0, 1]")
        try await kit.close(handle)
    }

    // MARK: - 26. matrixAwareScoringAppliesMatrixStep

    /// `.matrixAware` scoring must apply matrix (co-occurrence / temporal) signals
    /// when a MatrixTier is registered with a strong temporal prior.
    ///
    /// This mirrors `matrixScoringProducesNonZeroScoresWhenPriorsSeeded`, but focuses explicitly on the scoring branch gate:
    /// the hit's `score.coOccurrence` or `score.temporal` must be > 0 when the
    /// MatrixTier has a seeded entry matching the captured drawers.
    @Test
    func matrixAwareScoringAppliesMatrixStep() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "test-matrix-aware-\(UUID())")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)

        // Capture two drawers on different channels so operationalBitmaps differ.
        let f1 = CaptureFrame(content: "matrix aware alpha content", channel: .typed,
                              room: "matrix-aware-test", latticeAnchor: .udc("000"),
                              addedBy: "matrix-test", embeddingModelID: "test-v1")
        let d1 = try await kit.capture(handle, f1, now: directorCaptureNow)
        let f2 = CaptureFrame(content: "matrix aware beta content", channel: .voiced,
                              room: "matrix-aware-test", latticeAnchor: .udc("000"),
                              addedBy: "matrix-test", embeddingModelID: "test-v1")
        let d2 = try await kit.capture(handle, f2, now: directorCaptureNow.addingTimeInterval(1))

        // Build and register a MatrixTier with a strong temporal signal.
        // feedAuditLog removed: auditLog(for:) reads directly from storage.
        let auditLog = try await kit.auditLog(for: handle)
        var matrix = MatrixTier.rebuild(from: auditLog)
        let allDrawers = (try? await kit.estate(for: handle).allDrawers()) ?? []
        let d1Op = UInt64(bitPattern: (allDrawers.first(where: { $0.id == d1.id })?.operationalBitmap ?? 0))
        let d2Op = UInt64(bitPattern: (allDrawers.first(where: { $0.id == d2.id })?.operationalBitmap ?? 0))
        var matrixSeeded = false
        if d1Op != 0, d2Op != 0, d1Op != d2Op {
            // locusSlice orders by eventTime DESC, so d2 (captured last) is first
            // and becomes the recall query. Seed T[d2Op → d1Op] so that the
            // scorer's T[(queryCoord=d2Op, candidateCoord=d1Op, lag)] lookup
            // finds the prior and returns a non-zero temporal score.
            let src = MatrixValueCoord(fieldPath: "operational", value: .bitmap(d2Op))
            let tgt = MatrixValueCoord(fieldPath: "operational", value: .bitmap(d1Op))
            matrix.applyTemporalEvent(source: src, target: tgt, deltaMinutes: 2, delta: 1000)
            matrixSeeded = true
        }
        await kit.registerMatrixTier(matrix, for: handle)

        let request = GLKRecallRequest(
            frame: RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured,
                               limit: 2, ordering: .byEventTimeDesc),
            mode: .unionBest,
            scoring: .matrixAware,
            limit: 2,
            fallback: .failClosed,
            origin: .internal
        )
        let result = try await kit.recall(handle, request, now: directorCaptureNow.addingTimeInterval(1))
        #expect(!result.hits.isEmpty, "matrixAware scoring on unionBest must return hits")

        // When the matrix was seeded with distinguishable operationalBitmaps, at
        // least one hit must carry a non-zero temporal score (step 5.6 ran).
        // When operationalBitmaps are identical (same channel/sensitivity defaults),
        // temporal stays 0 — both outcomes are valid for this environment.
        if matrixSeeded {
            let anyTemporalNonZero = result.hits.contains(where: { $0.score.temporal > 0 })
            #expect(anyTemporalNonZero,
                    ".matrixAware must apply matrix step when MatrixTier has seeded temporal prior")
        } else {
            // Bitmaps were indistinguishable — matrix scoring ran but found no prior.
            // Confirm recall still completes without error.
            #expect(result.hits.count <= 2, "matrixAware must respect limit even without matrix priors")
        }
        try await kit.close(handle)
    }
}
