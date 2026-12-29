// PackagerConfidenceLevel.swift
//
// Part of the post-recall packager; GLKResultsPackager.swift's header gives
// the design constraints, response levels, confidence gate and row cutoff.

import Foundation
import LocusKit

/// Categorical confidence for the answer block (spec §5).
public enum PackagerConfidenceLevel: String, Sendable, Equatable {
    case confident
    case intermediate
    case weak
}
