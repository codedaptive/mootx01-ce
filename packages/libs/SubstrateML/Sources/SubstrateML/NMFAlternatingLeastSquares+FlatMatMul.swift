// NMFAlternatingLeastSquares+FlatMatMul.swift
//
// Flat-storage matrix products of `NMFAlternatingLeastSquares` (NMFAlternatingLeastSquares.swift).

import Foundation
import IntellectusLib

extension NMFAlternatingLeastSquares {
    // ----- Flat-storage matrix helpers. -----
    //
    // All three helpers use a fixed loop nest so per-cell accumulation order
    // and Float32 rounding are reproducible. Storage is flat [Float32] with
    // explicit (rows × cols).
    //
    // PERF: these three matMuls plus reconstructionErrorFlat are the entire
    // per-iteration cost of a dense NMF factorization. Bounds-checked
    // `[Float32]` subscripts block LLVM auto-vectorization, so each helper
    // takes unsafe buffer pointers over its operands so the inner products vectorize.
    // SAFETY: every subscript is a statically-derived row-major offset bounded
    // by the (rows × cols) the buffer was sized to — i*k+kk < m*k, kk*n+j <
    // k*n or rank*n, i*n+j < m*n, all by loop-bound construction. No index
    // comes from input data, so the bounds are provably in range and the
    // elided checks are pure overhead.

    /// C = A × B; A is m×k, B is k×n, result is m×n (flat row-major).
    static func matMulFlat(_ A: [Float32], m: Int, k: Int, B: [Float32], n: Int) -> [Float32] {
        var C = [Float32](repeating: 0, count: m * n)
        A.withUnsafeBufferPointer { ap in
            B.withUnsafeBufferPointer { bp in
                C.withUnsafeMutableBufferPointer { cp in
                    for i in 0..<m {
                        for kk in 0..<k {
                            let aik = ap[i * k + kk]
                            for j in 0..<n {
                                cp[i * n + j] += aik * bp[kk * n + j]
                            }
                        }
                    }
                }
            }
        }
        return C
    }

    /// C = Aᵀ × B; A is m×k stored row-major, B is m×n stored row-major,
    /// result C is k×n stored row-major.
    static func matMulAtBFlat(_ A: [Float32], m: Int, k: Int, B: [Float32], n: Int) -> [Float32] {
        var C = [Float32](repeating: 0, count: k * n)
        A.withUnsafeBufferPointer { ap in
            B.withUnsafeBufferPointer { bp in
                C.withUnsafeMutableBufferPointer { cp in
                    for i in 0..<m {
                        for kk in 0..<k {
                            let aik = ap[i * k + kk]
                            for j in 0..<n {
                                cp[kk * n + j] += aik * bp[i * n + j]
                            }
                        }
                    }
                }
            }
        }
        return C
    }

    /// C = A × Bᵀ; A is m×k, B is n×k (both row-major), result C is m×n.
    static func matMulABtFlat(_ A: [Float32], m: Int, k: Int, B: [Float32], n: Int) -> [Float32] {
        var C = [Float32](repeating: 0, count: m * n)
        A.withUnsafeBufferPointer { ap in
            B.withUnsafeBufferPointer { bp in
                C.withUnsafeMutableBufferPointer { cp in
                    for i in 0..<m {
                        for j in 0..<n {
                            var sum: Float32 = 0
                            for kk in 0..<k {
                                sum += ap[i * k + kk] * bp[j * k + kk]
                            }
                            cp[i * n + j] = sum
                        }
                    }
                }
            }
        }
        return C
    }
}
