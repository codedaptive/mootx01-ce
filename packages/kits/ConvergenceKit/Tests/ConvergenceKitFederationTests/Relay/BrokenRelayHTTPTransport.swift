// BrokenRelayHTTPTransport.swift — ConvergenceKitFederationTests
// Test transport whose every HostedRelay request fails with a network error.

import Foundation
@testable import ConvergenceKitFederation

/// Transport that always throws a network error.
/// Used to test error propagation without a server.
final class BrokenRelayHTTPTransport: RelayHTTPTransport, Sendable {
    enum FakeNetworkError: Error { case refused }

    func execute(_ request: RelayHTTPRequest) throws -> RelayHTTPResponse {
        throw FakeNetworkError.refused
    }
}
