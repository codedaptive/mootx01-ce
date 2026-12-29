// RecordingRelayHTTPTransport.swift — ConvergenceKitFederationTests
// Test transport that records every HostedRelay request and answers from per-URL stubs.

import Foundation
@testable import ConvergenceKitFederation

/// Transport that records all requests it receives.
/// Used to verify headers (bearer token, X-Sync-Protocol).
final class RecordingRelayHTTPTransport: RelayHTTPTransport, @unchecked Sendable {
    private let lock = NSLock()
    private(set) var recordedRequests: [RelayHTTPRequest] = []
    private var stubs: [URL: RelayHTTPResponse] = [:]

    func stub(url: URL, statusCode: Int, body: Data) {
        lock.lock()
        defer { lock.unlock() }
        stubs[url] = RelayHTTPResponse(statusCode: statusCode, body: body)
    }

    func execute(_ request: RelayHTTPRequest) throws -> RelayHTTPResponse {
        lock.lock()
        defer { lock.unlock() }
        recordedRequests.append(request)
        if let stub = stubs[request.url] { return stub }
        return RelayHTTPResponse(statusCode: 200, body: Data())
    }
}
