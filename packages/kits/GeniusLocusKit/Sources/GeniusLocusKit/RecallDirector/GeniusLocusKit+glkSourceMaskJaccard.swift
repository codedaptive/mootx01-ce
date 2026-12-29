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
    // MARK: - MMR similarity helpers

    /// Jaccard similarity between two source-lane bitsets.
    ///
    /// MMR similarity proxy for pairs where either candidate has no hydrated
    /// body (bitmapOnly or structured hydration, an empty body, a degraded
    /// step 9.5): candidates sourced from the same lanes carry correlated
    /// signal. Penalising them in the MMR pass raises topical diversity.
    /// When both candidates carry a body, step 10 uses the SubstrateML
    /// `ShingleSimilarity` set overload over the sets built once after
    /// step 9.5 (`mmrShinglesByID`) instead of this proxy.
    ///
    /// Returns 0 when both masks are zero (no shared lane evidence — treat
    /// as fully dissimilar).
    internal func glkSourceMaskJaccard(_ a: UInt16, _ b: UInt16) -> Float {
        let andBits = a & b
        let orBits  = a | b
        guard orBits != 0 else { return 0 }
        return Float(andBits.nonzeroBitCount) / Float(orBits.nonzeroBitCount)
    }
}
