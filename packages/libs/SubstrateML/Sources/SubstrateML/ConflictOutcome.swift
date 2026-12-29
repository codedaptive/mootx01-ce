// ConflictOutcome.swift
//
// Part of Deterministic Contradiction Projection v0.1; the overview is in ConflictProjection.swift.

import Foundation
import CryptoKit

/// The evaluation record (SUBSTRATEML_SPEC §5.27): identity, provenance, basis, and
/// reason codes. The explanation is BUILT from reason codes by the
/// caller; this type carries no generated prose.
public struct ConflictOutcome: Equatable, Sendable {
    public let kind: ConflictOutcomeKind
    /// Pair-order-invariant stable result identity.
    public let resultID: String
    public let ruleID: String
    public let ruleVersion: Int
    public let key: String
    public let dimension: String
    public let sourceDrawerIDs: [String]
    public let valueDigests: [String]
    /// Canonical temporal-basis bytes of the two claims, sorted
    /// (`t:pt:`, `t:iv:`, or `t:unknown`; SUBSTRATEML_SPEC §5.27,
    /// Canonical serialization).
    public let temporalBases: [String]
    public let reasons: [ConflictReason]

    /// Coordinate digest for redacted rendering (SUBSTRATEML_SPEC §5.27,
    /// Canonical serialization, `dcp1|coord|<key>|<dimension>`): the restricted
    /// line names the coordinate only through this digest — never the
    /// key, dimension, or value digests (enum domains are small, so
    /// value digests are guessable).
    public var coordinateDigest: String {
        ConflictIdentity.sha256Hex("dcp1|coord|\(key)|\(dimension)")
    }
}
