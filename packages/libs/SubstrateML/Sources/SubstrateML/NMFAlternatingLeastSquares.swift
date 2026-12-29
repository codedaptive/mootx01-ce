// NMFAlternatingLeastSquares.swift
// This file is over 150 lines because `factorize` is one 136-line function under the algorithm's notes.
//
// Non-negative matrix factorization via Lee-Seung multiplicative
// update rules per cookbook § 6.9 and § 8.9.
//
//   V ≈ W × H,  V ∈ R+^{m×n},  W ∈ R+^{m×k},  H ∈ R+^{k×n}
//
// All three matrices are constrained non-negative. The rank k is
// chosen by the caller (typical estate: k ∈ {4, 8, 16}). The
// substrate uses NMF on the F matrix (cookbook § 6.2) to surface
// latent "themes" and on the O matrix (§ 6.3) to surface
// co-occurrence factors.
//
// We use the Lee-Seung multiplicative update rules, which preserve
// non-negativity automatically without explicit projection:
//
//   H_{kj} ← H_{kj}  ·  (Wᵀ V)_{kj}  /  (Wᵀ W H + ε)_{kj}
//   W_{ik} ← W_{ik}  ·  (V Hᵀ)_{ik}  /  (W H Hᵀ + ε)_{ik}
//
// Initialization: uniform random in [0, 1) from SplitMix64 seeded
// by the caller. Bit-identical across cells because SplitMix64 is
// the substrate's canonical PRNG.
//
// Convergence: iterate until reconstruction error change drops
// below tolerance, or maxIterations reached. The error is RMS:
//   err = sqrt(Σ (V - WH)^2 / (m·n))
//
// Input preconditions (enforced at entry; violations trigger precondition):
//   - V is rectangular: every row has the same column count.
//   - All entries of V are finite (no NaN, no Inf).
//   - All entries of V are ≥ 0 (the Lee-Seung theorem requires V ≥ 0;
//     negative input violates the non-negativity theorem and produces
//     undefined output).
//
// Used by:
//   § 6.9    NMF definition (this file)
//   § 8.9    NMF over F matrix (latent themes)
//   § 11.11  recall_by_latent_factor primitive
//   § 11.12  recall_loading_on_factor primitive
//   § 15     Dreaming daemon rule 4 (monthly NMF rerun)

import Foundation
import IntellectusLib

public enum NMFAlternatingLeastSquares {

    /// Factorize V ≈ W × H with rank k via Lee-Seung multiplicative
    /// updates. SplitMix64-seeded initialization yields bit-identical
    /// results across cells given identical inputs.
    ///
    /// VizGraph telemetry: when monitoring is enabled, emits
    /// `VizGraphSignals.nmfFactor` with the final reconstruction error,
    /// tagged by estate, matrix dimensions, and rank. The emit is a
    /// no-op (single atomic-bool load) when monitoring is off.
    ///
    /// - Parameters:
    ///   - V: The input non-negative matrix (m × n).
    ///   - rank: Target latent rank k.
    ///   - maxIterations: Lee-Seung iteration cap.
    ///   - tolerance: Convergence tolerance on reconstruction error.
    ///   - seed: SplitMix64 seed for W/H initialisation.
    ///   - estate: Estate identifier for VizGraph telemetry.
    ///   - ts: Caller-supplied epoch seconds for telemetry.
    public static func factorize(V: [[Float32]],
                                 rank: Int,
                                 maxIterations: Int = 100,
                                 tolerance: Float32 = 1e-4,
                                 seed: UInt64 = 0xDEADBEEFCAFEBABE,
                                 estate: String = "",
                                 ts: Double = 0)
                                -> NMFFactorization {
        precondition(!V.isEmpty, "V must have at least one row")
        let m = V.count
        let n = V[0].count
        precondition(n > 0, "V must have at least one column")
        precondition(rank > 0 && rank <= min(m, n),
                     "rank must be positive and at most min(m, n)")

        // Domain preconditions: rectangular, finite, non-negative.
        // Negative or non-finite input violates the Lee-Seung theorem;
        // ragged rows corrupt the flat-storage index arithmetic below.
        for i in 0..<m {
            precondition(V[i].count == n,
                         "V is not rectangular: row 0 has \(n) columns but row \(i) has \(V[i].count)")
            for j in 0..<n {
                let v = V[i][j]
                precondition(v.isFinite, "V[\(i)][\(j)] is not finite (\(v))")
                precondition(v >= 0, "V[\(i)][\(j)] is negative (\(v)): NMF requires V ≥ 0")
            }
        }

        // Convert nested-array input V to flat [Float32] for the
        // hot loops. The flat matMul helpers (+FlatMatMul) all operate on flat
        // row-major storage with explicit (rows, cols) dimensions;
        // this eliminates the inner-loop double bounds-check +
        // double pointer-deref that nested arrays force per cell
        // access. Loop nest order and reduction order are preserved
        // exactly so NMF conformance vector CRC 0x300bf633 remains
        // byte-identical.
        var Vflat = [Float32](repeating: 0, count: m * n)
        for i in 0..<m {
            let row = V[i]
            for j in 0..<n { Vflat[i * n + j] = row[j] }
        }

        var rng = SplitMix64(seed: seed)
        var Wflat = [Float32](repeating: 0, count: m * rank)
        for i in 0..<(m * rank) {
            Wflat[i] = Float32(rng.next() & 0xFFFF) / Float32(0xFFFF)
        }
        var Hflat = [Float32](repeating: 0, count: rank * n)
        for i in 0..<(rank * n) {
            Hflat[i] = Float32(rng.next() & 0xFFFF) / Float32(0xFFFF)
        }

        var prevError: Float32 = .greatestFiniteMagnitude
        var iterations = 0
        let eps: Float32 = 1e-9

        for it in 0..<maxIterations {
            iterations = it + 1

            // H update: H *= (Wᵀ V) / (Wᵀ W H + eps)
            let WtV  = matMulAtBFlat(Wflat, m: m, k: rank, B: Vflat, n: n)
            let WtW  = matMulAtBFlat(Wflat, m: m, k: rank, B: Wflat, n: rank)
            let WtWH = matMulFlat(WtW,  m: rank, k: rank, B: Hflat, n: n)
            for kk in 0..<rank {
                for j in 0..<n {
                    let idx = kk * n + j
                    let num = WtV[idx]
                    let den = WtWH[idx] + eps
                    var v = Hflat[idx] * num / den
                    if v < 0 { v = 0 }
                    Hflat[idx] = v
                }
            }

            // W update: W *= (V Hᵀ) / (W H Hᵀ + eps)
            let VHt  = matMulABtFlat(Vflat, m: m, k: n, B: Hflat, n: rank)
            let HHt  = matMulABtFlat(Hflat, m: rank, k: n, B: Hflat, n: rank)
            let WHHt = matMulFlat(Wflat, m: m, k: rank, B: HHt, n: rank)
            for i in 0..<m {
                for kk in 0..<rank {
                    let idx = i * rank + kk
                    let num = VHt[idx]
                    let den = WHHt[idx] + eps
                    var v = Wflat[idx] * num / den
                    if v < 0 { v = 0 }
                    Wflat[idx] = v
                }
            }

            // Convergence check
            let err = reconstructionErrorFlat(V: Vflat, W: Wflat, H: Hflat, m: m, n: n, rank: rank)
            if abs(prevError - err) < tolerance { break }
            prevError = err
        }

        let finalError = reconstructionErrorFlat(V: Vflat, W: Wflat, H: Hflat, m: m, n: n, rank: rank)

        // Convert flat back to nested for the public API.
        var W = [[Float32]](repeating: [], count: m)
        for i in 0..<m {
            var row = [Float32](repeating: 0, count: rank)
            for kk in 0..<rank { row[kk] = Wflat[i * rank + kk] }
            W[i] = row
        }
        var H = [[Float32]](repeating: [], count: rank)
        for kk in 0..<rank {
            var row = [Float32](repeating: 0, count: n)
            for j in 0..<n { row[j] = Hflat[kk * n + j] }
            H[kk] = row
        }

        let result = NMFFactorization(W: W, H: H, rank: rank,
                                      iterations: iterations, finalError: finalError)

        // VizGraph emit: nmf.factor — factorisation complete.
        // Value = final reconstruction error (how well V ≈ W × H).
        // The Topology theme-overlay layer uses the factor matrices W and H
        // to assign latent-theme colours to nodes; this signal fires once
        // the matrices are ready for that rendering pass.
        //
        // Off-path when monitoring is disabled: single Atomic<Bool> load
        // + branch. No arithmetic in the autoclosure unless monitoring is on.
        Intellectus.report(.metric(
            name: VizGraphSignals.nmfFactor,
            value: Double(result.finalError),
            tags: [
                "estate": estate,
                "rows": "\(m)",
                "cols": "\(n)",
                "rank": "\(rank)",
            ],
            ts: ts
        ))

        return result
    }

}
