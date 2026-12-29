import Foundation
import GeniusLocusKit
import LocusKit

/// The select slot: the score columns read, how member values aggregate per
/// unit, the threshold ops, whether explicit revisions apply, and the pick.
public struct ComposedSelect: Sendable, Equatable, Codable {
    /// The signals scored, one column each, in this order. Each at most once.
    public let score: [ScoreSignal]
    /// How a unit's member values become its score.
    public let aggregate: ScoreAggregate
    /// Membership filters, applied in order; each reads a column `score`
    /// requests.
    public let thresholds: [UnitThreshold]
    /// Run `applyRevisions` before the pick.
    public let revisions: Bool
    /// Which units the pick keeps: the latest, every unit, or the latest with
    /// the unit it replaced.
    public let pick: PickMode

    /// A select slot.
    public init(score: [ScoreSignal], aggregate: ScoreAggregate, thresholds: [UnitThreshold],
                revisions: Bool, pick: PickMode) {
        self.score = score
        self.aggregate = aggregate
        self.thresholds = thresholds
        self.revisions = revisions
        self.pick = pick
    }
}
