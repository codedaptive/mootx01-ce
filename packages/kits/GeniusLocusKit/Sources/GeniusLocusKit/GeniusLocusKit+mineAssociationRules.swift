// GeniusLocusKit+mineAssociationRules.swift
//
// Wires pairwise ARM and multi-antecedent Apriori mining to live
// GeniusLocusKit estates.
//
// Two entry points:
//
//   mineAssociationRules(estate:thresholds:)
//     Reads the estate's registered `MatrixTier`, adapts its
//     `coOccurrence` map to a `MatrixO`, and delegates to
//     `mineAssociationRules(matrix:activeRowCount:thresholds:)` in
//     SubstrateML. Returns `[AssociationRule]`.
//
//   mineAprioriRules(estate:thresholds:)
//     Reads the current audit log via `currentAuditLog(in:)`,
//     converts each entry to `RowAuditEntry`, builds `RowAttributeView`
//     rows, and delegates to `AprioriMining.mine(rows:thresholds:)`.
//     Returns `[AprioriRule]`.
//
//   This file holds mineAssociationRules; mineAprioriRules sits in
//   GeniusLocusKit+mineAprioriRules.swift and the MatrixTier adapter in
//   GeniusLocusKit+adaptToMatrixO.swift.
//
//
// Approximations:
//
//   - MatrixTier.coOccurrence stores only upper-triangle pairs (no
//     diagonal). Single-item support O[A,A] is estimated as
//     `liveRowCount` (an upper bound). Confidence and lift are
//     therefore conservative lower bounds. Full correctness requires
//     MatrixTier to store diagonal counts.
//
//   - Multi-bit `.bitmap`, `.string`, and `.bytes` coordinate values
//     cannot be projected losslessly into the 6-bit Item model and are
//     skipped during adaptation. Only `.integer` and single-bit
//     `.bitmap` (bit-position) coordinates produce ARM items.
//
// Extension pattern: `public extension GeniusLocusKit` places these
// methods in the same module as the actor, giving access to
// `internal var matrixTiers` and `internal func auditLog(for:)`.
// This is the same pattern used by MaintenanceReads, RecallDirector,
// and all other Brain-layer extensions.

import Foundation
import OSLog
import SubstrateML
import SubstrateTypes

// MARK: - Public mining surface

public extension GeniusLocusKit {

    // MARK: Pairwise ARM

    /// Mine pairwise association rules from the estate's registered matrix tier.
    ///
    /// Returns an empty array — not an error — when no `MatrixTier` has
    /// been registered for the estate (a fresh estate with no prior
    /// `registerMatrixTier(_:for:)` call is silent, not broken).
    ///
    /// See file-header comment for documented approximations.
    ///
    /// - Parameters:
    ///   - estate: handle for the target estate.
    ///   - thresholds: minimum support and confidence gates.
    /// - Returns: rules sorted ascending on packed `(antecedent, consequent)`
    ///   key, matching the SubstrateML ARM emission order.
    func mineAssociationRules(
        estate: EstateHandle,
        thresholds: MiningThresholds
    ) -> [AssociationRule] {
        guard let tier = matrixTiers[estate] else { return [] }
        let (matrix, rowCount) = adaptToMatrixO(tier)
        // Explicit module qualification avoids name shadowing by the
        // instance method `mineAssociationRules(estate:thresholds:)`
        // defined in the same extension.
        return SubstrateML.mineAssociationRules(matrix: matrix,
                                                activeRowCount: rowCount,
                                                thresholds: thresholds)
    }

}
