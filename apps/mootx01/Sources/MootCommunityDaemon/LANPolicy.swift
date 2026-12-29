// LANPolicy.swift
// LANPolicy: a LAN-family (CORE-08) contract model, byte-shape-exact from apps/mootx01/Contracts/community-1.1/contract.json and the lan.json fixture.
//
// ELIGIBILITY INVARIANT (CORE-08)
// ────────────────────────────────────────────────────────────────────────────
// A record is LAN-addressable ONLY when ALL three conditions hold:
//   1. sensitivity ∈ {normal, elevated}  — "below restricted" per fixture
//      lan-policy-mixed-eligibility policyDescription
//   2. exportEligible == true
//   3. lanEligible == true
//
// This is checked at serve time (not just at start time), so an eligibility
// change takes effect for all subsequent requests without restarting the server.

import Foundation
import AriaMCP
import ServingLib

/// The eligibility counts and human-readable policy description.
///
/// eligibleCount and ineligibleCount are computed LIVE from the capture
/// ledger at call time (not cached). Counts reflect the current effective
/// policy even when the server is stopped.
///
/// policyDescription is the fixed contract string from the fixture:
///   "Only explicitly LAN-eligible and export-eligible records below
///    restricted sensitivity are served."
public struct LANPolicy: Sendable {
    /// Records currently meeting all three LAN eligibility criteria.
    public let eligibleCount: Int
    /// Records present in the ledger but failing at least one criterion.
    public let ineligibleCount: Int
    /// Human-readable policy description (fixed string per contract fixture).
    public let policyDescription: String

    public init(eligibleCount: Int, ineligibleCount: Int, policyDescription: String) {
        self.eligibleCount = eligibleCount
        self.ineligibleCount = ineligibleCount
        self.policyDescription = policyDescription
    }

    public func toJSONValue() -> JSONValue {
        .object([
            "eligibleCount":    .integer(Int64(eligibleCount)),
            "ineligibleCount":  .integer(Int64(ineligibleCount)),
            "policyDescription": .string(policyDescription),
        ])
    }
}
