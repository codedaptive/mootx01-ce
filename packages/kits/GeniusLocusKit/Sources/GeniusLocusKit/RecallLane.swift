import Foundation
import CorpusKit
import FactExtractionKit

/// Identifies a recall lane that is not yet available in this version.
///
/// Carried by `GeniusLocusKitError.recallLaneUnavailable` so callers can
/// branch on the specific missing lane without string matching.
public enum RecallLane: String, Sendable, Equatable {
    /// The CorpusKit BM25 + vector lane.
    case corpus
    /// The standalone vector similarity lane.
    case vector
    /// The matrix co-occurrence / temporal signal lane. Used by the `.matrixAware`
    /// scoring pipeline's step 5.6 (RecallDirector) and requires a registered MatrixTier.
    case matrix
}
