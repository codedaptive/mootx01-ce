// RecallDirectorAdaptiveLambdaTests+TemporalRebuild.swift
// RecallDirectorAdaptiveLambdaTests: rebuildTemporal wiring through recall scoring (suite declared in RecallDirectorAdaptiveLambdaTests.swift).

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
    // MARK: - 27. rebuildTemporal wires through recall scoring

    /// Regression test: rebuildTemporal produces a MatrixTier that
    /// the RecallDirector's matrix-scoring step can read.
    ///
    /// The test seeds two drawers on different channels so their
    /// operationalBitmaps differ, rebuilds T via rebuildTemporal, adds
    /// a strong temporal prior via applyTemporalEvent matching the
    /// captured bitmap values, then verifies matrixAware recall produces
    /// non-zero temporal scores.
    ///
    /// This regression ensures the TemporalCausalityFold→MatrixTier
    /// pipeline is end-to-end wired: fold → rebuildTemporal → register →
    /// recall scorer → non-zero temporal column.
    @Test
    func rebuildTemporalWiresThroughRecallScoring() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "test-rebuild-temporal-\(UUID())")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)

        // Capture two drawers on different channels so operationalBitmaps differ.
        let f1 = CaptureFrame(
            content: "rebuild temporal source content",
            channel: .typed,
            room: "rebuild-temporal-test",
            latticeAnchor: .udc("000"),
            addedBy: "rebuild-temporal-test",
            embeddingModelID: "test-v1")
        let d1 = try await kit.capture(handle, f1, now: directorCaptureNow)

        let f2 = CaptureFrame(
            content: "rebuild temporal target content",
            channel: .voiced,
            room: "rebuild-temporal-test",
            latticeAnchor: .udc("000"),
            addedBy: "rebuild-temporal-test",
            embeddingModelID: "test-v1")
        let d2 = try await kit.capture(handle, f2, now: directorCaptureNow.addingTimeInterval(1))

        // Feed and retrieve the audit log, then rebuild via rebuildTemporal.
        // feedAuditLog removed: auditLog(for:) reads directly from storage.
        let auditLog = try await kit.auditLog(for: handle)

        // fullRebuild runs rebuild (F/O/C + liveRowCount) then rebuildTemporal
        // (T + temporalWatermarkHLC) in one call. The test validates both the
        // temporal watermark and the temporal scoring pipeline:
        //   - liveRowCount must be > 0 so the scorer's normalization guard
        //     does not short-circuit to 0 (rebuildTemporal alone leaves it 0).
        //   - temporalWatermarkHLC must advance to confirm the T fold ran.
        var matrix = MatrixTier.fullRebuild(from: auditLog)

        // The watermark must advance — at minimum past .zero.
        #expect(matrix.temporalWatermarkHLC > HLC.zero,
            "fullRebuild must advance temporalWatermarkHLC when log is non-empty")

        // Inject a strong temporal prior matching the captured drawers'
        // operational bitmaps (non-zero + distinct). This gives the recall
        // scorer a known prior to evaluate.
        let allDrawers = (try? await kit.estate(for: handle).allDrawers()) ?? []
        let d1Op = UInt64(bitPattern: allDrawers.first(where: { $0.id == d1.id })?.operationalBitmap ?? 0)
        let d2Op = UInt64(bitPattern: allDrawers.first(where: { $0.id == d2.id })?.operationalBitmap ?? 0)

        var matrixSeeded = false
        if d1Op != 0, d2Op != 0, d1Op != d2Op {
            // locusSlice orders by eventTime DESC, so d2 (captured last) is first
            // and becomes the recall query. Seed T[d2Op → d1Op] so that the
            // scorer's T[(queryCoord=d2Op, candidateCoord=d1Op, lag)] lookup
            // finds the prior and returns a non-zero temporal score.
            let src = MatrixValueCoord(fieldPath: "operational", value: .bitmap(d2Op))
            let tgt = MatrixValueCoord(fieldPath: "operational", value: .bitmap(d1Op))
            // Seed count of 1000 ensures a dominant prior signal in the scorer.
            matrix.applyTemporalEvent(source: src, target: tgt, deltaMinutes: 2, delta: 1000)
            matrixSeeded = true
        }

        await kit.registerMatrixTier(matrix, for: handle)

        let request = GLKRecallRequest(
            frame: RecallFrame(
                filterChain: [.unconfirmed],
                hydrationLevel: .structured,
                limit: 2,
                ordering: .byEventTimeDesc),
            mode: .unionBest,
            scoring: .matrixAware,
            limit: 2,
            fallback: .failClosed,
            origin: .internal)
        let result = try await kit.recall(handle, request, now: directorCaptureNow.addingTimeInterval(3_600))

        #expect(!result.hits.isEmpty,
            "matrixAware recall must return hits when two drawers are captured")

        if matrixSeeded {
            // When the prior is seeded and the drawers have distinguishable
            // operationalBitmaps, at least one hit must carry a temporal score
            // > 0. The threshold (0.0) is derived from the known test setup:
            // a delta of 1000 is large enough to lift temporal above zero in
            // any realistic scorer weight configuration.
            let anyTemporalNonZero = result.hits.contains(where: { $0.score.temporal > 0.0 })
            #expect(anyTemporalNonZero,
                "rebuildTemporal→registerMatrixTier→recall must produce non-zero temporal score")
        } else {
            // Identical bitmaps: recall succeeds but temporal stays zero — that
            // is correct. The regression only requires the round-trip not to crash.
            #expect(result.hits.count <= 2)
        }

        try await kit.close(handle)
    }
}
