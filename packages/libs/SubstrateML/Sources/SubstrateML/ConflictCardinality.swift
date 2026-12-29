// ConflictCardinality.swift
//
// Part of Deterministic Contradiction Projection v0.1; the overview is in ConflictProjection.swift.

import Foundation
import CryptoKit

// MARK: - Rules

/// Predicate cardinality (SUBSTRATEML_SPEC §5.27, Registered dimensions).
public enum ConflictCardinality: Equatable, Sendable {
    case single
    case set
    case bag
    case unknown
}
