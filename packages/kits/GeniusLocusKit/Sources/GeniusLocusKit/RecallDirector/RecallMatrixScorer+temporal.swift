import LocusKit
import SubstrateTypes

extension RecallMatrixScorer {
    /// T-matrix temporal-causality score for active lag buckets.
    ///
    /// For each (queryCoord, candidateCoord, lagBucket) triple where
    /// lagBucket is in activeLags, looks up
    /// T[MatrixTemporalKey(source: queryCoord, target: candidateCoord, lagBucket)].
    /// Missing entries return 0. Normalized by liveRowCount.
    ///
    /// Access count is bounded by |queryCoords| × |candidateCoords| × |activeLags|
    /// — never a full-matrix scan.
    ///
    /// Returns 0.0 when any input set is empty or the estate has no live rows.
    ///
    /// - Parameters:
    ///   - queryCoords:     Coords of the reference candidate (source of temporal event).
    ///   - candidateCoords: Coords of the candidate being scored (target).
    ///   - activeLags:      Log-spaced lag buckets to query (e.g. MatrixTier.lagBuckets).
    ///   - matrix:          The in-memory MatrixTier for this estate.
    func temporal(queryCoords: [MatrixValueCoord],
                  candidateCoords: [MatrixValueCoord],
                  activeLags: [Int],
                  matrix: MatrixTier) -> Float {
        guard matrix.liveRowCount > 0,
              !queryCoords.isEmpty,
              !candidateCoords.isEmpty,
              !activeLags.isEmpty else { return 0 }
        var sum: Int64 = 0
        for q in queryCoords {
            for c in candidateCoords {
                for lag in activeLags {
                    let key = MatrixTemporalKey(source: q, target: c, lagBucket: lag)
                    sum += matrix.temporalCausality[key] ?? 0
                }
            }
        }
        return Float(sum) / Float(matrix.liveRowCount)
    }

    /// `temporal` over the DECAYED T projection (§8.13): identical
    /// (query, candidate, lag) walk over Double weights.
    func temporalDecayed(queryCoords: [MatrixValueCoord],
                         candidateCoords: [MatrixValueCoord],
                         activeLags: [Int],
                         matrix: MatrixTier) -> Float {
        guard matrix.liveRowCount > 0,
              !queryCoords.isEmpty,
              !candidateCoords.isEmpty else { return 0 }
        var sum: Double = 0
        for q in queryCoords {
            for c in candidateCoords {
                for lag in activeLags {
                    let key = MatrixTemporalKey(source: q, target: c, lagBucket: lag)
                    sum += matrix.temporalCausalityDecayed[key] ?? 0
                }
            }
        }
        return Float(sum / Double(matrix.liveRowCount))
    }
}
