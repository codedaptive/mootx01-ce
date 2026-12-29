import LocusKit
import SubstrateTypes

/// Computes per-candidate matrix scores from the estate's MatrixTier.
///
/// Implements sparse F/C/O/T scoring per spec §14. All methods perform
/// keyed lookups into pre-built sparse dictionaries — never a full-matrix
/// scan. The caller (RecallDirector.recallUnionBest) drives the scorer
/// over the candidate buffer after buffer population and before the MMR
/// pass, so matrix signals influence the greedy selection order.
///
/// Spec label → MatrixTier property:
///   F (field presence)  → MatrixTier.fieldPresence: [MatrixFieldCell: Int64]
///   C (correlation)     → MatrixTier.correlation(for:) = F[cell] / liveRowCount
///   O (co-occurrence)   → MatrixTier.coOccurrence: [MatrixCoOccurKey: Int64]
///   T (temporal)        → MatrixTier.temporalCausality: [MatrixTemporalKey: Int64]
struct RecallMatrixScorer {

    // MARK: - fieldFit

    /// Field fit: the correlation mass of the field values a CANDIDATE shares
    /// with the query anchor.
    ///
    /// For each bitmap field the anchor and the candidate both carry, the
    /// bits set in BOTH bitmaps are the shared field values; the score is the
    /// sum over those shared cells of C[field, bit] = F[field, bit] /
    /// liveRowCount. A candidate that carries none of the anchor's field
    /// values reads 0; one that carries all of them reads the anchor's own
    /// mass. The score must depend on the candidate: a query-only sum would give
    /// every candidate the same number and rank nothing. Each shared cell weighs
    /// its estate correlation, so a value most rows carry counts more than a rare
    /// one; whether a formula should invert that (rarity as information) is a
    /// formula decision, not this column's.
    ///
    /// Sparse keyed lookups per shared bit — never a full-matrix scan.
    /// Returns 0.0 when either coordinate list is empty, no field is shared,
    /// the shared fields carry non-bitmap values, or the estate has no live
    /// rows.
    ///
    /// - Parameters:
    ///   - queryCoords:     the anchor's field-value pairs (the top locus
    ///                      row under the frame's bitmap predicates).
    ///   - candidateCoords: the scored candidate's field-value pairs.
    ///   - matrix:          the in-memory MatrixTier for this estate.
    func fieldFit(queryCoords: [MatrixValueCoord], candidateCoords: [MatrixValueCoord],
                  matrix: MatrixTier) -> Float {
        guard matrix.liveRowCount > 0, !queryCoords.isEmpty, !candidateCoords.isEmpty else { return 0 }
        // The candidate's bitmap per field (OR-folded should a field repeat).
        var candidateBits: [String: UInt64] = [:]
        for coord in candidateCoords {
            guard case .bitmap(let bitmap) = coord.value, bitmap != 0 else { continue }
            candidateBits[coord.fieldPath, default: 0] |= bitmap
        }
        var sum: Double = 0
        for coord in queryCoords {
            // Only bitmap coords contribute to F; non-bitmap coords feed O/T only.
            guard case .bitmap(let bitmap) = coord.value, bitmap != 0,
                  let theirs = candidateBits[coord.fieldPath] else { continue }
            // Walk the SHARED set bits via trailing-zero-count; mirrors
            // MatrixTier.applyCapture and avoids the 0..<64 scan.
            var b = bitmap & theirs
            while b != 0 {
                let bitPos = b.trailingZeroBitCount
                let cell = MatrixFieldCell(fieldPath: coord.fieldPath, bitPosition: bitPos)
                sum += matrix.correlation(for: cell)
                b &= b &- 1
            }
        }
        return Float(sum)
    }
}
