// LANEligibilityOutcome.swift
// LANEligibilityOutcome: a LAN-family (CORE-08) contract model, byte-shape-exact from apps/mootx01/Contracts/community-1.1/contract.json and the lan.json fixture.

import Foundation
import AriaMCP
import ServingLib

/// Result of a lan_refresh_eligibility call.
///
/// updated{eligibleCount, ineligibleCount}: live counts recomputed from the
///   capture ledger; the LIVE server (if active) now filters with the new counts.
/// refused{reason}: policy forbids a refresh (e.g. lan-policy-forbidden).
/// failed{reason}: unexpected error recomputing eligibility.
public enum LANEligibilityOutcome: Sendable {
    case updated(eligibleCount: Int, ineligibleCount: Int)
    case refused(reason: String)
    case failed(reason: String)

    public func toJSONValue() -> JSONValue {
        switch self {
        case let .updated(eligible, ineligible):
            return .object([
                "outcome":         .string("updated"),
                "eligibleCount":   .integer(Int64(eligible)),
                "ineligibleCount": .integer(Int64(ineligible)),
            ])
        case let .refused(reason):
            return .object([
                "outcome": .string("refused"),
                "reason":  .string(reason),
            ])
        case let .failed(reason):
            return .object([
                "outcome": .string("failed"),
                "reason":  .string(reason),
            ])
        }
    }
}
