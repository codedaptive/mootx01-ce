// LANAuthentication.swift
// LANAuthentication: a LAN-family (CORE-08) contract model, byte-shape-exact from apps/mootx01/Contracts/community-1.1/contract.json and the lan.json fixture.
//
// AUTHENTICATION (CORE-08)
// ────────────────────────────────────────────────────────────────────────────
// A bearer token is minted at lan_start. The token is a UUIDv4 string.
// LANAuthentication states:
//   valid      — token exists and has not expired
//   expired    — token was minted but its validity window has passed
//   notObtained — no token has ever been minted (not started, or stopped before token)

import Foundation
import AriaMCP
import ServingLib

/// Authentication state of the active LAN credential.
///
/// Wire values are exact strings from the contract (valid, expired, notObtained).
public enum LANAuthentication: String, Sendable, Codable {
    /// Token exists and has not expired. Requests with this token are served.
    case valid       = "valid"
    /// Token was minted but the validity window has passed.
    /// Serving continues (socket still bound) but fetch requests are rejected
    /// with a distinguishable `lan-credential-expired` error code.
    case expired     = "expired"
    /// No token has ever been minted for this serving session.
    case notObtained = "notObtained"

    /// Serialize to JSONValue.
    public func toJSONValue() -> JSONValue { .string(rawValue) }
}
