// MatrixTier+applyTemporalEvent.swift
//
// The T-matrix cell update. The matrix tier and its
// coordinate model are described in MatrixTier.swift.

import Foundation
import SubstrateTypes
// SubstrateML is imported here to access TemporalCausalityFold,
// the canonical T-matrix engine (cookbook §6.4). Importing SubstrateML
// (algorithms) does not invert the kit layering graph.
import SubstrateML

extension MatrixTier {
    /// Update one cell of the temporal matrix. The dreaming daemon drives
    /// this in production. The rebuild and incremental paths share this
    /// entry point.
    public mutating func applyTemporalEvent(
        source: MatrixValueCoord,
        target: MatrixValueCoord,
        deltaMinutes: Int,
        delta: Int64 = 1
    ) {
        guard deltaMinutes > 0,
              deltaMinutes <= Self.temporalWindowMinutes else { return }
        let bucket = Self.lagBucket(forMinutes: deltaMinutes)
        let key = MatrixTemporalKey(source: source,
                                    target: target,
                                    lagBucket: bucket)
        addT(key: key, delta: delta)
    }
}
