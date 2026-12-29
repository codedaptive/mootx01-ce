// ConflictOutcomeKind.swift
//
// Part of Deterministic Contradiction Projection v0.1; the overview is in ConflictProjection.swift.

import Foundation
import CryptoKit

// MARK: - Outcomes

/// Exactly one primary outcome per evaluated pair (SUBSTRATEML_SPEC §5.27,
/// Outcome precedence).
public enum ConflictOutcomeKind: String, Equatable, Sendable {
    case invalidInput = "invalid_input"
    case irrelevant = "irrelevant"
    case agreement = "agreement"
    case compatiblePlurality = "compatible_plurality"
    case historicalSuccession = "historical_succession"
    case provenContradiction = "proven_contradiction"
    case candidateReview = "candidate_review"
}
