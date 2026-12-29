import CorpusKit
import CorpusKitWholeRecordDense
import EngramLib
import Foundation
import MootProductIdentity
import OSLog
import LocusKit
import SubstrateML
import SynapseKit

public extension GeniusLocusKit {
    /// Resolve the shape's binary-lane metric. Unknown values
    /// degrade to Hamming per the shape contract.
    internal func binaryMetric(for shape: RecallShape?) -> DenseMetric {
        shape?.binaryMetric == "jaccard" ? .binary(.jaccard) : .binary(.hamming)
    }

    /// Resolve the shape's float-lane metric. Maps the
    /// string selector on `RecallShape.floatMetric` to a concrete `FloatMetric`
    /// value for the dense embedding lane. Unknown strings and nil shapes both
    /// degrade to `.cosine` per the shape contract — a shape must degrade, never
    /// fail. Callers that omit a shape also get `.cosine`.
    internal func floatMetric(for shape: RecallShape?) -> FloatMetric {
        switch shape?.floatMetric {
        case "l2": return .l2
        case "dot": return .dot
        default: return .cosine
        }
    }
}
