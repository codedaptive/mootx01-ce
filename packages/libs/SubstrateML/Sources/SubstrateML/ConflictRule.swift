// ConflictRule.swift
//
// Part of Deterministic Contradiction Projection v0.1; the overview is in ConflictProjection.swift.

import Foundation
import CryptoKit

/// A versioned dimension rule (SUBSTRATEML_SPEC §5.27, Registered
/// dimensions). v0.1 rules are code, not data.
public struct ConflictRule: Sendable {
    public let ruleID: String
    public let version: Int
    public let dimension: String
    public let aliases: [String]
    public let cardinality: ConflictCardinality
    /// Normalize a raw object string to a typed value; nil = the value
    /// does not parse under this rule (InvalidInput at evaluation).
    public let normalize: @Sendable (String) -> TypedConflictValue?

    public init(
        ruleID: String, version: Int, dimension: String,
        aliases: [String] = [], cardinality: ConflictCardinality,
        normalize: @escaping @Sendable (String) -> TypedConflictValue?
    ) {
        self.ruleID = ruleID
        self.version = version
        self.dimension = dimension
        self.aliases = aliases
        self.cardinality = cardinality
        self.normalize = normalize
    }
}
