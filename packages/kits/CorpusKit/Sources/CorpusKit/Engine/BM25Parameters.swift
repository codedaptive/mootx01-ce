// BM25Parameters.swift
//
// The BM25 hyperparameters (k1, b) BM25Weighting builds with.

import Foundation

/// BM25 hyperparameters. Defaults follow Robertson-Sparck Jones recommendations.
public struct BM25Parameters: Sendable, Equatable {
    /// Term frequency saturation constant. Default: 1.5.
    public var k1: Double
    /// Length normalization constant. Default: 0.75.
    public var b: Double

    public init(k1: Double = 1.5, b: Double = 0.75) {
        self.k1 = k1
        self.b = b
    }
}
