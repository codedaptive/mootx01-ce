// NMFAlternatingLeastSquares+MatMul.swift
//
// Nested-array matrix products of `NMFAlternatingLeastSquares` (NMFAlternatingLeastSquares.swift).

import Foundation
import IntellectusLib

extension NMFAlternatingLeastSquares {
    // ----- Nested-array helpers for callers outside factorize(). -----

    /// C = A × B; A is m×k, B is k×n, result is m×n.
    static func matMul(_ A: [[Float32]], _ B: [[Float32]]) -> [[Float32]] {
        let m = A.count
        let kDim = A[0].count
        let n = B[0].count
        var C = Array(repeating: Array(repeating: Float32(0), count: n), count: m)
        for i in 0..<m {
            for k in 0..<kDim {
                let aik = A[i][k]
                for j in 0..<n {
                    C[i][j] += aik * B[k][j]
                }
            }
        }
        return C
    }

    /// C = Aᵀ × B; A is m×k, B is m×n, result is k×n.
    static func matMulAtB(_ A: [[Float32]], _ B: [[Float32]]) -> [[Float32]] {
        let m = A.count
        let kDim = A[0].count
        let n = B[0].count
        precondition(B.count == m)
        var C = Array(repeating: Array(repeating: Float32(0), count: n), count: kDim)
        for i in 0..<m {
            for k in 0..<kDim {
                let aik = A[i][k]
                for j in 0..<n {
                    C[k][j] += aik * B[i][j]
                }
            }
        }
        return C
    }

    /// C = A × Bᵀ; A is m×k, B is n×k, result is m×n.
    static func matMulABt(_ A: [[Float32]], _ B: [[Float32]]) -> [[Float32]] {
        let m = A.count
        let kDim = A[0].count
        let n = B.count
        precondition(B[0].count == kDim)
        var C = Array(repeating: Array(repeating: Float32(0), count: n), count: m)
        for i in 0..<m {
            for j in 0..<n {
                var sum: Float32 = 0
                for k in 0..<kDim {
                    sum += A[i][k] * B[j][k]
                }
                C[i][j] = sum
            }
        }
        return C
    }
}
