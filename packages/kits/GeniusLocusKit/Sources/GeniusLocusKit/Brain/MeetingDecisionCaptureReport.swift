import CryptoKit
import Foundation
import LocusKit
import SubstrateML

/// One transcript's filing outcome.
public struct MeetingDecisionCaptureReport: Sendable {
    /// The parse outcome (accepted + rejected lines).
    public let extraction: MeetingDecisionExtraction
    /// Ids of facts filed THIS call, in transcript order.
    public let filedFactIDs: [String]
    /// Ids skipped because an identical fact was already on file
    /// (deterministic-id replay).
    public let skippedExistingIDs: [String]
    /// `Replaces decision <id>` references, keyed by the filed (or
    /// skipped) fact id — the supersession wiring input.
    public let replacesByFactID: [String: String]
}
