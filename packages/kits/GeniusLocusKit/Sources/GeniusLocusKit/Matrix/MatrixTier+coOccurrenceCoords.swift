// MatrixTier+coOccurrenceCoords.swift
//
// The O coordinates of one capture bundle. The matrix tier and its
// coordinate model are described in MatrixTier.swift.

import Foundation
import SubstrateTypes
// SubstrateML is imported here to access TemporalCausalityFold,
// the canonical T-matrix engine (cookbook §6.4). Importing SubstrateML
// (algorithms) does not invert the kit layering graph.
import SubstrateML

extension MatrixTier {
    /// The (field, value) coordinates one capture bundle contributes to
    /// O. Each bitmap field collapses into ONE coordinate carrying its
    /// bitmap value (the cookbook's O is field-value, not field-bit);
    /// non-bitmap fields contribute directly. Shared by `applyCapture`
    /// (counts) and `decayedCoOccurrence` (weighted projection).
    static func coOccurrenceCoords(
        bitmapFields: [(String, UInt64)],
        valueFields: [MatrixValueCoord]
    ) -> [MatrixValueCoord] {
        var coords: [MatrixValueCoord] = valueFields
        coords.reserveCapacity(valueFields.count + bitmapFields.count)
        for (path, bitmap) in bitmapFields where bitmap != 0 {
            coords.append(MatrixValueCoord(fieldPath: path,
                                           value: .bitmap(bitmap)))
        }
        return coords
    }
}
