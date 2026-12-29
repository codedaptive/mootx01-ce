// NMFFactorization.swift
//
// The result of `NMFAlternatingLeastSquares.factorize` (NMFAlternatingLeastSquares.swift).

import Foundation
import IntellectusLib

public struct NMFFactorization: Sendable {
    public let W: [[Float32]]      // m × k
    public let H: [[Float32]]      // k × n
    public let rank: Int
    public let iterations: Int
    public let finalError: Float32

    public init(W: [[Float32]], H: [[Float32]],
                rank: Int, iterations: Int, finalError: Float32) {
        self.W = W
        self.H = H
        self.rank = rank
        self.iterations = iterations
        self.finalError = finalError
    }
}
