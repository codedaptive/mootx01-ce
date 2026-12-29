// NMFAlternatingLeastSquares+ReconstructionError.swift
//
// Reconstruction error of `NMFAlternatingLeastSquares` (NMFAlternatingLeastSquares.swift).

import Foundation
import IntellectusLib

extension NMFAlternatingLeastSquares {
    /// Public reconstruction-error API on nested arrays. Keeps the
    /// existing callsite signature; converts to flat internally.
    public static func reconstructionError(V: [[Float32]],
                                           W: [[Float32]],
                                           H: [[Float32]]) -> Float32 {
        let m = V.count
        let n = V[0].count
        let rank = W[0].count
        var Vflat = [Float32](repeating: 0, count: m * n)
        for i in 0..<m {
            let row = V[i]
            for j in 0..<n { Vflat[i * n + j] = row[j] }
        }
        var Wflat = [Float32](repeating: 0, count: m * rank)
        for i in 0..<m {
            let row = W[i]
            for kk in 0..<rank { Wflat[i * rank + kk] = row[kk] }
        }
        var Hflat = [Float32](repeating: 0, count: rank * n)
        for kk in 0..<rank {
            let row = H[kk]
            for j in 0..<n { Hflat[kk * n + j] = row[j] }
        }
        return reconstructionErrorFlat(V: Vflat, W: Wflat, H: Hflat, m: m, n: n, rank: rank)
    }

    /// Reconstruction error against flat-storage W and H, computing
    /// R = W × H on the fly. The loop nest fixes the reduction order.
    static func reconstructionErrorFlat(V: [Float32], W: [Float32], H: [Float32],
                                        m: Int, n: Int, rank: Int) -> Float32 {
        let R = matMulFlat(W, m: m, k: rank, B: H, n: n)
        var err: Float32 = 0
        // SAFETY: idx = i*n+j < m*n == V.count == R.count by loop bounds.
        V.withUnsafeBufferPointer { vp in
            R.withUnsafeBufferPointer { rp in
                for i in 0..<m {
                    for j in 0..<n {
                        let idx = i * n + j
                        let d = vp[idx] - rp[idx]
                        err += d * d
                    }
                }
            }
        }
        return (err / Float32(m * n)).squareRoot()
    }
}
