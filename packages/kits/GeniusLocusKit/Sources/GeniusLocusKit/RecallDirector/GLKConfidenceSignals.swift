// GLKConfidenceSignals.swift
//
// Part of the post-recall packager; GLKResultsPackager.swift's header gives
// the design constraints, response levels, confidence gate and row cutoff.

import Foundation
import LocusKit

/// The four gate signals computed by the packager, rounded to 2 decimals per
/// spec §5 (keeps tokens flat).
public struct GLKConfidenceSignals: Sendable, Equatable {
    /// m1: (score[0] − score[1]) / max(score[0], ε). Top-margin.
    public let margin: Double
    /// m2: normalised Spearman footrule agreement between the lexical and span
    /// order of span-scored hits in the top-10. 1.0 = both orders agree
    /// exactly; 0.0 = completely reversed.
    public let laneAgreement: Double
    /// m3: population std deviation of span cosines over the span-scored hits
    /// in the top-10. Near 0 = no semantic spread; near 1 = strong spread.
    public let denseSpread: Double
    /// m4: word-boundary containment of answer text in top citation.
    public let containment: Bool

    public init(margin: Double, laneAgreement: Double,
                denseSpread: Double, containment: Bool) {
        self.margin = margin
        self.laneAgreement = laneAgreement
        self.denseSpread = denseSpread
        self.containment = containment
    }
}
