// LANStopOutcome.swift
// LANStopOutcome: a LAN-family (CORE-08) contract model, byte-shape-exact from apps/mootx01/Contracts/community-1.1/contract.json and the lan.json fixture.

import Foundation
import AriaMCP
import ServingLib

/// Result of a lan_stop call.
///
/// stopped: socket closed, endpoint is no longer serving.
/// failed{reason}: stop encountered an unexpected error (socket close failed).
public enum LANStopOutcome: Sendable {
    case stopped
    case failed(reason: String)

    public func toJSONValue() -> JSONValue {
        switch self {
        case .stopped:
            return .object(["outcome": .string("stopped")])
        case let .failed(reason):
            return .object([
                "outcome": .string("failed"),
                "reason":  .string(reason),
            ])
        }
    }
}
