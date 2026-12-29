// MatrixTemporalKey.swift
//
// The directional T-matrix key of the matrix tier. The matrix tier and its
// coordinate model are described in MatrixTier.swift.

import Foundation
import SubstrateTypes
// SubstrateML is imported here to access TemporalCausalityFold,
// the canonical T-matrix engine (cookbook §6.4). Importing SubstrateML
// (algorithms) does not invert the kit layering graph.
import SubstrateML

/// A directional (source → target) lag-bucketed key for the T matrix.
/// Lag buckets are log2 of minute differences clamped to
/// `MatrixTier.lagBuckets`.
public struct MatrixTemporalKey: Hashable, Sendable, Codable {
    public let source: MatrixValueCoord
    public let target: MatrixValueCoord
    public let lagBucket: Int

    public init(source: MatrixValueCoord,
                target: MatrixValueCoord,
                lagBucket: Int) {
        self.source = source
        self.target = target
        self.lagBucket = lagBucket
    }
}
