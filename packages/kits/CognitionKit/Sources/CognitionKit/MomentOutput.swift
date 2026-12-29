import Foundation
import GeniusLocusKit
import NeuronKit
import SubstrateML
import SubstrateTypes

/// Moment recipe output: the OR-reduced window signature and ranked
/// comparison candidates, plus observation counts per window.
public struct MomentOutput: Sendable, Equatable {
    /// Signature and ranked comparison windows from the MomentSignature lens.
    public let result: MomentSignatureResult
    /// Count of fingerprints in the primary window.
    public let windowCount: Int
    /// Count of fingerprints in each comparison window, in input order.
    /// Windows whose fingerprint count was zero contributed no candidate.
    public let comparisonCounts: [Int]

    public init(result: MomentSignatureResult, windowCount: Int,
                comparisonCounts: [Int]) {
        self.result = result
        self.windowCount = windowCount
        self.comparisonCounts = comparisonCounts
    }
}
