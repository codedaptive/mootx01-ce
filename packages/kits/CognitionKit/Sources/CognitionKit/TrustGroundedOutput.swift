import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

/// Provenance-weighted grounding output: the synthesized context, the
/// drawer ids in trust order (most authoritative first), how many are
/// high-trust, and optionally each drawer's confidence mapped through a
/// calibration curve (nil when no model id is supplied or the estate has no
/// calibration history for that model).
public struct TrustGroundedOutput: Sendable {
    /// The synthesized, trust-ordered context document. Never persisted
    /// (NeuronKit C-9) — handed to a foundation model.
    public let context: ContextDocument
    /// Recalled drawer ids, most-trusted first.
    public let rankedIDs: [String]
    /// Count of high-trust rows (canonical or user source type).
    public let highTrustCount: Int
    /// Per-drawer calibrated confidence values in trust order, or nil when
    /// no `modelID` was supplied to `run` or when the estate holds no
    /// calibration curve for the requested model.
    public let calibratedConfidences: [CalibratedValue]?

    public init(context: ContextDocument, rankedIDs: [String], highTrustCount: Int,
                calibratedConfidences: [CalibratedValue]? = nil) {
        self.context = context
        self.rankedIDs = rankedIDs
        self.highTrustCount = highTrustCount
        self.calibratedConfidences = calibratedConfidences
    }
}
