// ConflictIdentity.swift
//
// Part of Deterministic Contradiction Projection v0.1; the overview is in ConflictProjection.swift.

import Foundation
import CryptoKit

enum ConflictIdentity {
    static func sha256Hex(_ input: String) -> String {
        SHA256.hash(data: Data(input.utf8))
            .map { String(format: "%02x", $0) }.joined()
    }

    /// Pair-order-invariant result identity (SUBSTRATEML_SPEC §5.27,
    /// Canonical serialization): the two stable
    /// IDs sorted lexicographically, joined with `+`, re-digested.
    static func pairID(_ a: String, _ b: String) -> String {
        let sorted = [a, b].sorted()
        return sha256Hex("dcp1|pair|\(sorted[0])+\(sorted[1])")
    }
}
