// NMFDoubleFrobeniusSquared.swift
// This file is over 150 lines because `factorize` uses the private `epsilon` and the private f64 helpers
// `matMulTransposeLeft`, `matMulTransposeRight` and `matMul`, which no other file can see.
//
// Double-precision NMF with Frobenius-squared (||O - WH||_F^2) convergence
// criterion and floored initialization.
//
// !! PRODUCTION GATE — NOT FOR PRODUCTION USE !!
//
// This variant is kept for benchmarking against the canonical f32/RMS
// `NMFAlternatingLeastSquares`.
//
// DO NOT WIRE ANY PRODUCTION CONSUMER TO THIS VARIANT.
// It must pass `docs/validation/substrate_math_performance/` benchmarking
// (iteration count to convergence, wall-time, memory, recall-quality impact)
// against `NMFAlternatingLeastSquares` before any consumer may use it.
//
// Any SIMD, Metal, or BLAS acceleration for this f64 variant also
// carries FMA-divergence risk and is itself subject to perf-eval-before-
// production (the scalar path is the gated floor; do NOT ship
// vectorised paths for this variant without separate benchmarking).
//
// CORRECTNESS CONFORMANCE: Despite the production gate, this implementation
// is conformance-gated: the scalar path must produce bit-identical output
// given identical inputs. Conformance vector: `nmf_double_frobenius_squared.json` (canonical seed
// 0xCAFEBABEDEADBEEF; this variant's default seed is 0xC0FFEE_BABE_BEEF).
//
// Algorithm:
//   Multiplicative Lee-Seung updates, f64 arithmetic.
//   Convergence: |lastError - err| < tolerance (Frobenius² delta, not RMS).
//   Init: SplitMix64 with floor `max(raw, 1e-3)` on every cell.
//   ε: 1e-9 added to denominators.
//
// Spec cross-reference: SUBSTRATEML_SPEC.md § 5.4b
//
// Used by: nobody in production — see gate above.

import Foundation

// MARK: - Engine

/// Double-precision NMF using Frobenius-squared convergence criterion.
///
/// !! PRODUCTION GATE — NOT FOR PRODUCTION USE !!
///
/// This is the f64/Frobenius² variant, kept so a benchmark can compare it
/// against the canonical f32 RMS algorithm. Benchmark before using in production.
///
/// For all production use, call `NMFAlternatingLeastSquares.factorize` instead.
public enum NMFDoubleFrobeniusSquared {

    /// Default convergence iteration cap.
    public static let defaultMaxIterations: Int = 100

    /// Convergence tolerance on the Frobenius² delta `|lastError - err|`.
    /// Note: this is NOT the same convergence criterion as `NMFAlternatingLeastSquares`,
    /// which converges on RMS error delta. The different criterion is part of
    /// what the benchmark must evaluate.
    public static let defaultTolerance: Double = 1e-6

    /// Numeric epsilon added to multiplicative-update denominators to
    /// prevent division by zero when a denominator approaches zero.
    private static let epsilon: Double = 1e-9

    /// Run the double-precision multiplicative-update NMF.
    ///
    /// !! PRODUCTION GATE — NOT FOR PRODUCTION USE !!
    ///
    /// Factorize a dense `rows × cols` row-major non-negative matrix `o`
    /// into W (`rows × rank`) and H (`rank × cols`) such that `o ≈ W·H`,
    /// `W ≥ 0`, `H ≥ 0`.
    ///
    /// The `seed` controls the deterministic SplitMix64 initial fill; two
    /// replicas running on the same input with the same seed produce
    /// bit-identical factorizations.
    ///
    /// The canonical production variant is `NMFAlternatingLeastSquares.factorize`.
    /// Do not use this variant in production until it has passed substrate
    /// math performance benchmarking.
    ///
    /// - Parameters:
    ///   - o: The input non-negative matrix, dense row-major, `rows × cols`.
    ///   - rows: Row count of `o`.
    ///   - cols: Column count of `o`.
    ///   - rank: Target latent rank k.
    ///   - seed: SplitMix64 seed for deterministic W/H initialization.
    ///     Default is `0xC0FFEE_BABE_BEEF`.
    ///   - maxIterations: Multiplicative-update iteration cap.
    ///   - tolerance: Convergence threshold on `|lastError - err|` (Frobenius²).
    public static func factorize(
        o: [Double],
        rows: Int,
        cols: Int,
        rank: Int,
        seed: UInt64 = 0xC0FFEE_BABE_BEEF,
        maxIterations: Int = defaultMaxIterations,
        tolerance: Double = defaultTolerance
    ) -> NMFDoubleFrobeniusSquaredFactorization {
        precondition(o.count == rows * cols, "o shape mismatch: expected \(rows * cols) elements, got \(o.count)")
        precondition(rank > 0, "rank must be positive")
        precondition(rows > 0, "rows must be positive")
        precondition(cols > 0, "cols must be positive")

        // SplitMix64 with floored init: max(raw, 1e-3). The floor prevents
        // exact-zero initial cells from sticking at zero under the
        // multiplicative update. NMFAlternatingLeastSquares uses a 16-low-bit
        // PRNG with no floor; the floor is part of this variant's algorithm.
        var rng = NMFDoubleFrobeniusSquaredRNG(state: seed)
        var w = (0..<rows * rank).map { _ in rng.nextUnitNonNeg() }
        var h = (0..<rank * cols).map { _ in rng.nextUnitNonNeg() }

        var lastError = Double.infinity
        var iterations = 0

        for it in 0..<maxIterations {
            iterations = it + 1

            // H ← H ⊙ (Wᵀ·O) / (Wᵀ·W·H + ε)
            let wtO   = matMulTransposeLeft(w, rows, rank, o,   rows, cols)   // rank × cols
            let wtW   = matMulTransposeLeft(w, rows, rank, w,   rows, rank)   // rank × rank
            let wtWH  = matMul(wtW, rank, rank, h, rank, cols)                 // rank × cols
            for i in 0..<h.count {
                h[i] = h[i] * wtO[i] / (wtWH[i] + epsilon)
            }

            // W ← W ⊙ (O·Hᵀ) / (W·H·Hᵀ + ε)
            let oHt   = matMulTransposeRight(o, rows, cols, h, rank, cols)    // rows × rank
            let hHt   = matMulTransposeRight(h, rank, cols, h, rank, cols)    // rank × rank
            let wHHt  = matMul(w, rows, rank, hHt, rank, rank)                // rows × rank
            for i in 0..<w.count {
                w[i] = w[i] * oHt[i] / (wHHt[i] + epsilon)
            }

            // Convergence check: Frobenius² delta (NOT RMS).
            let err = frobeniusSquared(o: o, rows: rows, cols: cols, w: w, h: h, rank: rank)
            if abs(lastError - err) < tolerance { lastError = err; break }
            lastError = err
        }

        return NMFDoubleFrobeniusSquaredFactorization(
            w: w, h: h,
            rows: rows, cols: cols, rank: rank,
            reconstructionError: lastError,
            iterations: iterations
        )
    }

    // MARK: - Dense linear-algebra helpers (scalar f64)

    /// C = Aᵀ · B; A is `arows × acols`, B is `arows × bcols`. Result is `acols × bcols`.
    private static func matMulTransposeLeft(
        _ a: [Double], _ arows: Int, _ acols: Int,
        _ b: [Double], _ brows: Int, _ bcols: Int
    ) -> [Double] {
        precondition(arows == brows, "matMulTransposeLeft: inner-dim mismatch")
        var out = [Double](repeating: 0, count: acols * bcols)
        for i in 0..<acols {
            for j in 0..<bcols {
                var sum = 0.0
                for r in 0..<arows { sum += a[r * acols + i] * b[r * bcols + j] }
                out[i * bcols + j] = sum
            }
        }
        return out
    }

    /// C = A · Bᵀ; A is `arows × acols`, B is `brows × acols`. Result is `arows × brows`.
    private static func matMulTransposeRight(
        _ a: [Double], _ arows: Int, _ acols: Int,
        _ b: [Double], _ brows: Int, _ bcols: Int
    ) -> [Double] {
        precondition(acols == bcols, "matMulTransposeRight: inner-dim mismatch")
        var out = [Double](repeating: 0, count: arows * brows)
        for i in 0..<arows {
            for j in 0..<brows {
                var sum = 0.0
                for c in 0..<acols { sum += a[i * acols + c] * b[j * bcols + c] }
                out[i * brows + j] = sum
            }
        }
        return out
    }

    /// C = A · B; A is `arows × acols`, B is `brows × bcols`. `acols` must equal `brows`.
    private static func matMul(
        _ a: [Double], _ arows: Int, _ acols: Int,
        _ b: [Double], _ brows: Int, _ bcols: Int
    ) -> [Double] {
        precondition(acols == brows, "matMul: inner-dim mismatch")
        var out = [Double](repeating: 0, count: arows * bcols)
        for i in 0..<arows {
            for j in 0..<bcols {
                var sum = 0.0
                for c in 0..<acols { sum += a[i * acols + c] * b[c * bcols + j] }
                out[i * bcols + j] = sum
            }
        }
        return out
    }
}
