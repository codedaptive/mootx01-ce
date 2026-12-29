// LANStatus.swift
// LANStatus: a LAN-family (CORE-08) contract model, byte-shape-exact from apps/mootx01/Contracts/community-1.1/contract.json and the lan.json fixture.
//
// RESTART POLICY (frozen-policy: default-off)
// ────────────────────────────────────────────────────────────────────────────
// On coordinator init, serving state is always `stopped`. This is the "frozen
// policy" reading: the default policy baked at build time is OFF; authority is
// the `hasAuthority` flag passed at init, and nothing (neither authority nor
// serving state) is persisted. The acceptance criterion
// "Restart does not silently restore serving" is enforced structurally by
// initializing ServingState.stopped unconditionally at init time.

import Foundation
import AriaMCP
import ServingLib

/// The discriminated-union result of moot_community_lan_status.
///
/// Fixture shapes (lan.json):
///   stopped           — serving is off (default on fresh coordinator or after stop)
///   starting          — bind in progress (transient; not emitted in tests but present
///                       in the contract for robustness against slow network attach)
///   active{endpoint,authentication} — socket bound and accepting connections
///   interrupted{reason} — socket was lost mid-run (e.g. network interface removed)
///   blocked{reason}   — cannot serve (e.g. authority refused; not merely stopped)
///   failed{reason}    — unrecoverable internal error during serving
///
/// The five LAN error codes from the contract:
///   lan-authority-missing, lan-credential-expired, lan-network-unavailable,
///   lan-policy-forbidden, unexpected-failure.
public enum LANStatus: Sendable {
    case stopped
    case starting
    case active(endpoint: String, authentication: LANAuthentication)
    case interrupted(reason: String)
    case blocked(reason: String)
    case failed(reason: String)

    /// Serialize to JSONValue following the contract's discriminator-first shape.
    public func toJSONValue() -> JSONValue {
        switch self {
        case .stopped:
            return .object(["state": .string("stopped")])
        case .starting:
            return .object(["state": .string("starting")])
        case let .active(endpoint, auth):
            return .object([
                "state":          .string("active"),
                "endpoint":       .string(endpoint),
                "authentication": .string(auth.rawValue),
            ])
        case let .interrupted(reason):
            return .object([
                "state":  .string("interrupted"),
                "reason": .string(reason),
            ])
        case let .blocked(reason):
            return .object([
                "state":  .string("blocked"),
                "reason": .string(reason),
            ])
        case let .failed(reason):
            return .object([
                "state":  .string("failed"),
                "reason": .string(reason),
            ])
        }
    }
}
