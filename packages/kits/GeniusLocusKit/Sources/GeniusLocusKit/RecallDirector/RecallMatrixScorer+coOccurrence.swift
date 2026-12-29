import LocusKit
import SubstrateTypes

extension RecallMatrixScorer {
    /// O-matrix co-occurrence score between query and candidate coordinates.
    ///
    /// For each (queryCoord, candidateCoord) pair, looks up
    /// O[MatrixCoOccurKey(queryCoord, candidateCoord)]. Missing key pairs
    /// return 0 — sparse storage means only seen co-occurrences are stored.
    /// The raw count sum is normalized by liveRowCount.
    ///
    /// Access count is bounded by |queryCoords| × |candidateCoords| —
    /// never a full-matrix scan.
    ///
    /// Returns 0.0 when either coord set is empty or the estate has no live rows.
    ///
    /// - Parameters:
    ///   - queryCoords:     Coords of the reference candidate (query point).
    ///   - candidateCoords: Coords of the candidate being scored.
    ///   - matrix:          The in-memory MatrixTier for this estate.
    func coOccurrence(queryCoords: [MatrixValueCoord],
                      candidateCoords: [MatrixValueCoord],
                      matrix: MatrixTier) -> Float {
        guard matrix.liveRowCount > 0,
              !queryCoords.isEmpty,
              !candidateCoords.isEmpty else { return 0 }
        var sum: Int64 = 0
        for q in queryCoords {
            for c in candidateCoords {
                let key = MatrixCoOccurKey(q, c)
                sum += matrix.coOccurrence[key] ?? 0
            }
        }
        return Float(sum) / Float(matrix.liveRowCount)
    }

    /// `coOccurrence` over the DECAYED O projection (§8.13): identical key walk,
    /// Double weights instead of Int64 counts, same liveRowCount normalization.
    /// Reads the arm surface only; count scoring is untouched.
    func coOccurrenceDecayed(queryCoords: [MatrixValueCoord],
                             candidateCoords: [MatrixValueCoord],
                             matrix: MatrixTier) -> Float {
        guard matrix.liveRowCount > 0,
              !queryCoords.isEmpty,
              !candidateCoords.isEmpty else { return 0 }
        var sum: Double = 0
        for q in queryCoords {
            for c in candidateCoords {
                sum += matrix.coOccurrenceDecayed[MatrixCoOccurKey(q, c)] ?? 0
            }
        }
        return Float(sum / Double(matrix.liveRowCount))
    }
}
