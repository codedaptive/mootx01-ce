// ConflictReason.swift
//
// Part of Deterministic Contradiction Projection v0.1; the overview is in ConflictProjection.swift.

import Foundation
import CryptoKit

// MARK: - Reason codes

/// Stable API spellings (SUBSTRATEML_SPEC §5.27, Reason codes).
public enum ConflictReason: String, Equatable, Sendable, CaseIterable {
    case sameCoordinate = "same_coordinate"
    case valueEquivalent = "value_equivalent"
    case valuesExclusive = "values_exclusive"
    case cardinalityMulti = "cardinality_multi"
    case scopeMismatch = "scope_mismatch"
    case scopeUnknown = "scope_unknown"
    case validityOverlap = "validity_overlap"
    case validityDisjoint = "validity_disjoint"
    case validityUnknown = "validity_unknown"
    case acceptedSupersession = "accepted_supersession"
    case sourceBelowThreshold = "source_below_threshold"
    case parseAmbiguous = "parse_ambiguous"
    case ruleUnknown = "rule_unknown"
    case bucketTruncated = "bucket_truncated"
}
