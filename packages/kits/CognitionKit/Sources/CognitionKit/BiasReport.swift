import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

/// What the estate leans toward and away from.
public struct BiasReport: Sendable {
    /// Over-represented rooms (bias > 0), most-favored first.
    public let biasedFor: [CategoryBias]
    /// Under-represented / avoided rooms (bias < 0), most-avoided last.
    public let biasedAgainst: [CategoryBias]
    /// Per-parentNodeId withdrawal rate, most-dismissed first (ties by
    /// ascending nodeId).
    public let dismissal: [DismissalRate]
    /// Learned preference per parentNodeId (Bradley-Terry over confirmations as
    /// endorsements and withdrawals as dismissals), re-centered on
    /// neutral, strongest first. `strength > 0` = preferred by
    /// curation, `< 0` = disfavored, `≈ 0` = no curation signal yet.
    public let learned: [PreferenceStrength]

    public init(
        biasedFor: [CategoryBias], biasedAgainst: [CategoryBias],
        dismissal: [DismissalRate], learned: [PreferenceStrength]
    ) {
        self.biasedFor = biasedFor
        self.biasedAgainst = biasedAgainst
        self.dismissal = dismissal
        self.learned = learned
    }
}
