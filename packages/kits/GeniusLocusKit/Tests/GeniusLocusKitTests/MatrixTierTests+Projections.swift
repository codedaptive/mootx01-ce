// MatrixTierTests+Projections.swift
//
// MatrixTierTests: calibration, NMF factorization and the decayed O and T projections
// (suite declared in MatrixTierTests.swift).

import Testing
import SubstrateTypes
import Foundation
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated, byte-identical
// Swift+Rust implementations of every primitive listed in
// docs/engineering/HARNESS_REFERENCE.md. If you
// need SimHash, Hamming, OR-reduce, Fingerprint256 ops, HammingNN
// top-K, HLC, AuditGate, MatrixDecay, AuditLogFold, Bradley-Terry,
// NMF, FFT, eigenvalue centrality, or any other substrate primitive,
// it's already in SubstrateTypes / SubstrateKernel / SubstrateML.
// Specs: SUBSTRATETYPES_SPEC, SUBSTRATEKERNEL_SPEC and SUBSTRATEML_SPEC.
// Drift is caught by `make harness-validate-vectors`.
// ─────────────────────────────────────────────────────────────────
@testable import GeniusLocusKit

extension MatrixTierTests {

    // MARK: - Calibration

    @Test
    func calibrationDeflatesOverconfidence() {
        var registry = MatrixCalibrationRegistry()
        // Bucket 16 covers [0.80, 0.85). Feed 4 failures.
        for _ in 0..<4 {
            registry.record(modelID: "test.model",
                            claimedConfidence: 0.82,
                            outcome: .failure)
        }
        // And one success.
        registry.record(modelID: "test.model",
                        claimedConfidence: 0.82,
                        outcome: .success)
        let calibrated = registry.calibrate(modelID: "test.model",
                                            claimedConfidence: 0.82)
        #expect(abs(calibrated - 0.2) <= 1e-5)
        // Unknown model passes through.
        #expect(abs(registry.calibrate(modelID: "unknown",
                                       claimedConfidence: 0.5) - 0.5) <= 1e-9)
    }

    // MARK: - NMF

    @Test
    func nmfApproximatesInputMatrix() {
        // 3 × 3 rank-1-ish matrix; K = 1 should reconstruct closely.
        // MatrixNMF delegates to SubstrateML.NMFAlternatingLeastSquares (f32, RMS
        // error). For a perfect rank-1 input, the RMS error converges to 0.0.
        let o: [Double] = [
            1, 2, 3,
            2, 4, 6,
            3, 6, 9
        ]
        let f = MatrixNMF.factorize(
            o: o, rows: 3, cols: 3, k: 1,
            maxIterations: 200,
            tolerance: 1e-9
        )
        // RMS error from the canonical f32 substrate path: 0.0 for perfect rank-1.
        // The bound < 1e-3 is satisfied.
        #expect(f.reconstructionError < 1e-3,
            "rank-1 input should reconstruct with low RMS error via substrate NMF")
        // Loadings for row 0 should be a single-K vector (Float32).
        #expect(f.loadings(forRow: 0).count == 1)
    }

    @Test
    func nmfDeterministicAcrossRuns() {
        // Two calls with the same seed produce bit-identical Float32 W and H
        // via the canonical substrate NMFAlternatingLeastSquares.
        let o: [Double] = [1, 2, 3, 4]
        let a = MatrixNMF.factorize(o: o, rows: 2, cols: 2, k: 2,
                                    seed: 42, maxIterations: 20)
        let b = MatrixNMF.factorize(o: o, rows: 2, cols: 2, k: 2,
                                    seed: 42, maxIterations: 20)
        #expect(a.w == b.w)
        #expect(a.h == b.h)
    }

    // MARK: - S4-C decayed projections (§8.13)

    @Test("decayed O: one bundle, two coords, one half-life age → weight exactly 0.5")
    func decayedCoOccurrenceHalfLifePin() {
        // One capture bundle at t=0 carrying two coordinates → exactly one
        // O pair. Decay clock exactly one τ_O (60d) later → weight 0.5.
        // Cross-port pin: the Rust twin asserts the identical literal.
        let row = UUID(uuidString: "00000000-0000-0000-0000-000000000001")!
        var log = UnifiedAuditLog()
        log.add(captureEntry(row: row, field: "bm.x", value: .bitmap(1), at: hlc(0)))
        log.add(captureEntry(row: row, field: "bm.y", value: .bitmap(2), at: hlc(0)))
        let nowMs = Int64(60 * 86_400) * 1000
        let projection = MatrixTier.decayedCoOccurrence(from: log, nowMs: nowMs)
        #expect(projection.count == 1)
        let key = MatrixCoOccurKey(
            MatrixValueCoord(fieldPath: "bm.x", value: .bitmap(1)),
            MatrixValueCoord(fieldPath: "bm.y", value: .bitmap(2)))
        let weight = projection[key]
        #expect(weight != nil && abs(weight! - 0.5) < 1e-12)
    }

    @Test("decayed T rides rebuildTemporal's decay clock and stamps decayedAsOfMs")
    func decayedTemporalPin() {
        let rowA = UUID(uuidString: "00000000-0000-0000-0000-00000000000A")!
        let rowB = UUID(uuidString: "00000000-0000-0000-0000-00000000000B")!
        var log = UnifiedAuditLog()
        log.add(captureEntry(row: rowA, field: "bm.x", value: .bitmap(1), at: hlc(0)))
        log.add(captureEntry(row: rowB, field: "bm.x", value: .bitmap(2), at: hlc(600_000)))
        // Decay clock one τ_T (30d) after the pair's NEWER entry → 0.5.
        let nowMs = 600_000 + Int64(30 * 86_400) * 1000
        let tier = MatrixTier.rebuildTemporal(from: log, decayNowMs: nowMs)
        #expect(tier.decayedAsOfMs == nowMs)
        #expect(tier.temporalCausalityDecayed.count == 1)
        let weight = tier.temporalCausalityDecayed.values.first
        #expect(weight != nil && abs(weight! - 0.5) < 1e-12)
        // No decay clock → projections stay empty (counts untouched flow).
        let plain = MatrixTier.rebuildTemporal(from: log)
        #expect(plain.temporalCausalityDecayed.isEmpty && plain.decayedAsOfMs == 0)
    }
}
