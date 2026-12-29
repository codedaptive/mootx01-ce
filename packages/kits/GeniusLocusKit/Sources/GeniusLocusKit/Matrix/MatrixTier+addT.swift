// MatrixTier+addT.swift
//
// The T-matrix count update. The matrix tier and its
// coordinate model are described in MatrixTier.swift.

import Foundation
import SubstrateTypes
// SubstrateML is imported here to access TemporalCausalityFold,
// the canonical T-matrix engine (cookbook §6.4). Importing SubstrateML
// (algorithms) does not invert the kit layering graph.
import SubstrateML

extension MatrixTier {
    mutating func addT(key: MatrixTemporalKey, delta: Int64) {
        let next = (temporalCausality[key] ?? 0) + delta
        if next > 0 {
            temporalCausality[key] = next
        } else {
            temporalCausality.removeValue(forKey: key)
        }
    }
}
