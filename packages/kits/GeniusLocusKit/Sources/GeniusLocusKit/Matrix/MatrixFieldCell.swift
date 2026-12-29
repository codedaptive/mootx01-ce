// MatrixFieldCell.swift
//
// One F/C coordinate of the matrix tier. The matrix tier and its
// coordinate model are described in MatrixTier.swift.

import Foundation
import SubstrateTypes
// SubstrateML is imported here to access TemporalCausalityFold,
// the canonical T-matrix engine (cookbook §6.4). Importing SubstrateML
// (algorithms) does not invert the kit layering graph.
import SubstrateML

// MARK: - Coordinate types

/// One cell of the F (field-presence) and C (correlation) matrices.
/// `bitPosition` is in `0...63` — the substrate's 4-block fingerprints
/// store 64 bits per block (cookbook §3.8).
public struct MatrixFieldCell: Hashable, Sendable, Codable {
    public let fieldPath: String
    public let bitPosition: Int

    public init(fieldPath: String, bitPosition: Int) {
        precondition((0...63).contains(bitPosition),
                     "bitPosition out of 64-bit block range")
        self.fieldPath = fieldPath
        self.bitPosition = bitPosition
    }
}
