// GLKAnswerBlock.swift
//
// Part of the post-recall packager; GLKResultsPackager.swift's header gives
// the design constraints, response levels, confidence gate and row cutoff.

import Foundation
import LocusKit

/// The answer block in the packaged result (spec §5).
public struct GLKAnswerBlock: Sendable, Equatable {
    /// Composed answer text (supplied by the caller via GroundedSynthesis).
    public let text: String
    /// UUIDs of the top citations whose content the answer is grounded in.
    public let citationIDs: [RowID]
    /// Categorical confidence level ("confident" or "intermediate").
    /// WEAK responses carry no answer block, so this is never `.weak`.
    public let confidence: PackagerConfidenceLevel
    /// The four gate signals, rounded to 2 decimals.
    public let signals: GLKConfidenceSignals

    public init(text: String, citationIDs: [RowID],
                confidence: PackagerConfidenceLevel,
                signals: GLKConfidenceSignals) {
        self.text = text
        self.citationIDs = citationIDs
        self.confidence = confidence
        self.signals = signals
    }
}
