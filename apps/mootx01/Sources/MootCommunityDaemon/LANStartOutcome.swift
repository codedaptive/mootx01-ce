// LANStartOutcome.swift
// LANStartOutcome: a LAN-family (CORE-08) contract model, byte-shape-exact from apps/mootx01/Contracts/community-1.1/contract.json and the lan.json fixture.

import Foundation
import AriaMCP
import ServingLib

/// Result of a lan_start call.
///
/// started{endpoint, authentication}: socket bound, token minted, serving active.
/// denied{reason}: refused before binding — e.g. lan-authority-missing.
/// failed{reason}: unexpected error during bind or token mint.
public enum LANStartOutcome: Sendable {
    case started(endpoint: String, authentication: LANAuthentication)
    case denied(reason: String)
    case failed(reason: String)

    public func toJSONValue() -> JSONValue {
        switch self {
        case let .started(endpoint, auth):
            return .object([
                "outcome":        .string("started"),
                "endpoint":       .string(endpoint),
                "authentication": .string(auth.rawValue),
            ])
        case let .denied(reason):
            return .object([
                "outcome": .string("denied"),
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
