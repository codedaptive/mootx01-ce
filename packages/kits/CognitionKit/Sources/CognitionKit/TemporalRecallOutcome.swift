import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

/// The recipe's outcome: matches plus the window facts the tool surface
/// narrates (which windows applied and where they came from).
public struct TemporalRecallOutcome: Sendable {
    public let matches: [TemporalMatch]
    /// The applied windows (empty when none resolved — loose mode only).
    public let windows: [QueryDateWindow]
    /// "explicit" (from/to args), "parsed" (query text), or "none".
    public let windowSource: String
    public let mode: TemporalWindowMode
    /// The grab arm that supplied the candidates.
    public let grab: TemporalGrab
    /// The sliding-window pad (days) at which the member quorum was met;
    /// 0 = the stated window sufficed. Meaningless when `windows` is empty.
    public let appliedPad: Int
}
