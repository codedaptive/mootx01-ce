// StubbedRelayHTTPTransport.swift — ConvergenceKitFederationTests
// Test transport that answers every HostedRelay request with one fixed status code and body.

import Foundation
@testable import ConvergenceKitFederation

/// Transport that always returns a fixed status code and body.
/// Used to test HTTP status → SyncError mapping without a full fake server.
final class StubbedRelayHTTPTransport: RelayHTTPTransport, Sendable {
    private let statusCode: Int
    private let body: Data

    init(statusCode: Int, body: Data) {
        self.statusCode = statusCode
        self.body = body
    }

    func execute(_ request: RelayHTTPRequest) throws -> RelayHTTPResponse {
        RelayHTTPResponse(statusCode: statusCode, body: body)
    }
}
