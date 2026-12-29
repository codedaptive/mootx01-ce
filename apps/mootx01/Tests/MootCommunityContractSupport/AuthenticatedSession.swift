// AuthenticatedSession.swift
//
// The authenticated MCP session that ContractDaemonHarness.authenticate() returns
// and ContractDaemonHarness.call(method:arguments:session:) signs requests with.

import Foundation

// MARK: - Session

/// An authenticated MCP session established via the challenge/establish ceremony.
struct AuthenticatedSession: Sendable {
    let sessionIdentifier: [UInt8]
    let sessionKey: [UInt8]
    /// The HTTP origin (scheme + host + port) for all further requests.
    let origin: String
    /// The path portion of the MCP tool-call endpoint.
    let requestPath: String
    /// Monotonically increasing sequence counter for request MACs.
    private(set) var sequence: UInt64 = 0

    mutating func nextSequence() -> UInt64 {
        sequence += 1
        return sequence
    }
}
