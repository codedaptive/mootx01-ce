// GLKResultsPackager+classifyConfidence.swift
//
// Part of the post-recall packager; GLKResultsPackager.swift's header gives
// the design constraints, response levels, confidence gate and row cutoff.

import Foundation
import LocusKit

extension GLKResultsPackager {
    /// Classify the confidence level from computed signals and thresholds.
    func classifyConfidence(
        signals: GLKConfidenceSignals,
        thresholds: PackagerThresholds
    ) -> PackagerConfidenceLevel {
        // WEAK check first (fast exit for clearly uncertain results).
        if signals.margin < thresholds.t1Prime || signals.denseSpread < thresholds.t3Prime {
            return .weak
        }
        if signals.margin >= thresholds.t1
            && signals.laneAgreement >= thresholds.t2
            && signals.containment {
            return .confident
        }
        return .intermediate
    }
}
