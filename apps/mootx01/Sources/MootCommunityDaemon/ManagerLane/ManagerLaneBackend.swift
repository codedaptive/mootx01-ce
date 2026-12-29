// ManagerLaneBackend.swift
//
// What the manager lane router forwards admitted requests to.

import AriaMCP
import LoopbackHTTP
import ServingLib

/// What the manager lane forwards admitted requests to.
public protocol ManagerLaneBackend: Sendable {
    /// True when `name` is one of the daemon's community tools.
    func isCommunityTool(_ name: String) -> Bool
    /// Handles an admitted JSON-RPC request; nil for a notification.
    func handle(_ request: JSONRPCRequest) async -> JSONRPCResponse?
    func latticeResponse() async -> HTTPResponse
    func adminEstatesResponse() async -> HTTPResponse
}
