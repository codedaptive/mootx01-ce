// MatrixTier+correlation.swift
//
// The derived C matrix. The matrix tier and its
// coordinate model are described in MatrixTier.swift.

import Foundation
import SubstrateTypes
// SubstrateML is imported here to access TemporalCausalityFold,
// the canonical T-matrix engine (cookbook §6.4). Importing SubstrateML
// (algorithms) does not invert the kit layering graph.
import SubstrateML

extension MatrixTier {
    // MARK: Derived correlation

    /// C[field, bit] = F[field, bit] / N_rows. Returns 0.0 when the
    /// estate has no live rows.
    public func correlation(for cell: MatrixFieldCell) -> Double {
        guard liveRowCount > 0 else { return 0.0 }
        let count = Double(fieldPresence[cell] ?? 0)
        return count / Double(liveRowCount)
    }
}
