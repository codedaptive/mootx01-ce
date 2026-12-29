import Foundation

/// The matches of a walk-recall run, the stage that produced the final
/// result, and whether the ladder stopped early.
public struct WalkRecallOutcome: Sendable {
    /// The matches, in the stage's rank order.
    public let matches: [WalkMatch]
    /// Which stage produced the final result.
    public let stage: WalkStage
    /// Whether the ladder stopped early (Stage 1 was confident) or
    /// escalated to Stage 2 (Stage 1 was not confident enough).
    public let stoppedEarly: Bool

    public init(matches: [WalkMatch], stage: WalkStage, stoppedEarly: Bool) {
        self.matches = matches
        self.stage = stage
        self.stoppedEarly = stoppedEarly
    }
}
