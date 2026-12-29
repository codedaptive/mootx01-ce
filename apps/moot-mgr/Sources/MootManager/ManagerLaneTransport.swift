// ManagerLaneTransport.swift
//
// The manager lane's transport seam: sends one request.

/// Sends one lane request. A thrown `ManagerLaneReplyCap.TooLarge` is reported as
/// `.badResponse` on an authentication step and as `.replyTooLarge` on a
/// `call`'s JSON-RPC request; any other thrown error as `.unreachable`.
protocol ManagerLaneTransport: Sendable {
    func send(_ request: ManagerLaneHTTPRequest) async throws -> ManagerLaneHTTPResponse
}
